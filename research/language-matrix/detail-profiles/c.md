# C detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/c.md) · [Detail owner](../details/c.json)

Reviewed: 2026-10-12 UTC. Scope: F01-F04 reviewed against C23 working draft N3096 (2023-04-01), not final ISO/IEC 9899:2024. External mechanisms: GCC 15.2, rolling GLib views 2.89.x/2.90.0, GNU libc manual and Linux kernel documentation, each separately scoped; no installed-version qualification. Other families retain their earlier C11/C23 scope. 2026-10-12 check: C2y working-draft additions (named loops, case ranges, if declarations, _Countof) and the defer TS project are noted in the affected claims from WG14 editor's reports and the ISO project page; support levels remain C23-scoped.

Checkpoint 005 reviewed all 28 F01/F02 questions; checkpoint 006 freshly reviews all 40 F03/F04 questions, including inherited cells, with explicit partial and investigated-unknown limits. Other families are unchanged. Documentary evidence is neither new execution nor ANVL adoption; author proposal awaits independent review. 2026-10-12 check: reviewed all 81 F03/F04/F07/F12/F15/F23/F24 claims and the absent claims elsewhere for version sensitivity; no support level changed (C23 scope holds); added C2y/TS status to 4 notes (F02.labeled_exit, F04.fixed_array, F03.or_patterns, F20.defer) from S8-S11. Provider pages (GLib, CBMC, libhandler, etc.) were not re-fetched; the 11 investigated priority unknowns stay open; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | C23 N3096 6.3.2.1/6.5.16: assignment replaces a modifiable local object's value. For an ordinary pointer local, p = q changes p, independently of writing through *p; arrays are not assignable objects. | [S6](../profiles/c.md#source-s6) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | C23 N3096 6.7.3/6.3.2.1: a const-qualified local is not a modifiable lvalue. int *const p fixes the pointer value, not *p; const int *p instead restricts that access path. Modifying an actually const-defined object after casting is undefined behavior, not legal rebinding or deep immutability. | [S6](../profiles/c.md#source-s6) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | C23 N3096 6.2.1: declaration placement defines file, block and prototype scopes; labels have function scope. A nested declaration hides an outer entity in the same name space. This permits nested reuse, not unrestricted redeclaration of distinct no-linkage locals in one scope. | [S6](../profiles/c.md#source-s6) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | absent | For ordinary identifiers in portable C23, N3096 6.2.1 resolves the visible declaration by source scope, not by walking caller locals. Globals or explicit context pointers can carry ambient state but do not change this name-resolution rule; this is not an ecosystem-wide claim about interpreters written in C. | [S6](../profiles/c.md#source-s6) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | C23 N3096 6.2.1: declaration placement defines file, block and prototype scopes; labels have function scope. A nested declaration hides an outer entity in the same name space. This permits nested reuse, not unrestricted redeclaration of distinct no-linkage locals in one scope. | [S6](../profiles/c.md#source-s6) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | tooling | GCC 15.2 -Wuninitialized/-Wmaybe-uninitialized diagnose selected reads and branch-dependent paths; warnings can be errors but depend on optimization and can miss cases. Portable C23 does not require definite-assignment rejection: N3096 6.7.10 leaves an uninitialized automatic object's representation indeterminate, and 6.3.2.1 makes a value read of a never-address-taken uninitialized automatic local undefined. Static/thread objects have default initialization. Neither arbitrary values nor a guaranteed runtime trap is promised. | [S6](../profiles/c.md#source-s6), [D5](#source-d5) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | C23 N3096 6.6/6.7.1 distinguishes restricted constant expressions and enumeration constants from ordinary runtime const objects. constexpr defines named constant objects with required constant initialization; this is C23 draft evidence, not a C11 constexpr claim. const alone does not make a runtime initializer a constant expression. | [S6](../profiles/c.md#source-s6) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | C23 N3096 6.8.4 provides if/else and integer switch statements; switch cases can fall through. 6.5.15 provides the value-producing ?: expression, evaluating just its chosen arm after the condition. | [S6](../profiles/c.md#source-s6) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | C23 N3096 6.5.13-6.5.15: && skips its right operand when the left compares equal to zero; \|\| skips it when nonzero. Evaluated right operands follow a sequence point; ?: evaluates only its selected arm. Bitwise & and \| do not supply this guarantee. | [S6](../profiles/c.md#source-s6) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | C23 N3096 6.5.2.2/6.8.6.4: compatible function calls initialize parameters from arguments and return a result when non-void. Direct and indirect recursive cycles are expressly permitted; compatible declarations/types remain required. Recursion permission says nothing about bounded stack use. | [S6](../profiles/c.md#source-s6) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | C23 N3096 6.8.6.4 allows multiple return statements, each ending the current function. A non-void return carries a converted result; a void function uses return without an expression. Returning is not automatic release of separately acquired resources. | [S6](../profiles/c.md#source-s6) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | C23 N3096 6.5.2.2/6.8.6.4: compatible function calls initialize parameters from arguments and return a result when non-void. Direct and indirect recursive cycles are expressly permitted; compatible declarations/types remain required. Recursion permission says nothing about bounded stack use. | [S6](../profiles/c.md#source-s6) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | C23 N3096 6.5.16: assignment produces the assigned value but not an lvalue, permitting a = b = value or use in a condition. Its value production does not sequence the left and right operand evaluations relative to one another. | [S6](../profiles/c.md#source-s6) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | partial | C23 N3096 6.5/6.5.2.2/6.5.13-6.5.17: &&, \|\|, ?: and comma impose specific sequencing; a call occurs after argument/designator evaluation, but argument order is not left-to-right. Unsequenced conflicting accesses such as f(i++, i++) are undefined, not merely an unspecified choice of results. Function executions have separate non-interleaving rules. Parentheses/associativity alone do not impose evaluation order. | [S6](../profiles/c.md#source-s6) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | C23 N3096 6.8.5.1 tests the scalar condition before each body execution, allowing zero iterations on ordinary entry. A goto into a body is a distinct transfer and bypasses the initial test. | [S6](../profiles/c.md#source-s6) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | language | C23 N3096 6.8.5.2 tests after the body; ordinary entry therefore runs the body once before the test. Early break/return/goto can leave without evaluating that test. | [S6](../profiles/c.md#source-s6) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | C23 N3096 6.8.5.3 provides initialization, pre-test and post-body update. The programmer chooses endpoints: for (int i=0; i<n; ++i) visits [0,n) when n and the increment are representable; <= chooses a different bound. There is no automatic numeric-range overflow protection. | [S6](../profiles/c.md#source-s6) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | constructible | The inspected CBMC array-wipe example uses a classic for with i < len and array[i] to visit each element. C23 supplies this indexed construction, not range-for syntax or a built-in collection/iterator protocol; the caller must establish actual storage length and valid access. | [S6](../profiles/c.md#source-s6), [D4](#source-d4) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | C23 N3096 6.8.5 replaces an omitted for condition by a nonzero constant, so for (;;) is unconditional repetition until an explicit transfer. Its constant condition is excluded from the permission to assume termination for loops with nonconstant conditions and no IO, volatile, synchronization or atomic operations; those are not interchangeable empty-loop cases. | [S6](../profiles/c.md#source-s6) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | C23 N3096 6.8.6.3 terminates the innermost enclosing loop or switch. A switch nested inside a loop intercepts its own break; break is not a multi-level exit or a resource-cleanup operation. | [S6](../profiles/c.md#source-s6) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | C23 N3096 6.8.6.2 targets the innermost loop's continuation point. In for it proceeds to the update and then test; in while/do it proceeds to the respective condition test. A switch alone is not a continue target. | [S6](../profiles/c.md#source-s6) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | constructible | Use goto finished from an inner loop and place finished: ; immediately after the outer loop. The inspected ES.76 nested-for example is valid in the C99-and-later common subset and N3096 6.8.6.1 establishes the transfer. This is a manually placed exit label, not break with a loop-name operand; it remains within one function. Not in C23: the C2y working draft N3435 integrated N3355 Named/Labeled Loops (a follow-up on label placement was pending), so a future C may supply named break/continue. | [S6](../profiles/c.md#source-s6), [D6](#source-d6), [S8](../profiles/c.md#source-s8) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | In portable C23 N3096 6.8.5-6.8.6, loops are statements and break has no result operand. An assigned result local followed by break, or a helper returning a value, is an alternative construction, not a value carried by the loop's exit construct. | [S6](../profiles/c.md#source-s6) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | tooling | Clang 20.1.0 musttail on a return-call guarantees no unbounded stack growth from that tail edge even without optimization. Caller/callee argument counts, similar types and calling convention must match; variadics are excluded. Local/parameter lifetimes end before the call, so passing their addresses onward is undefined. This extension is not a portable C23 guarantee for ordinary recursive returns or unmarked edges. | [S6](../profiles/c.md#source-s6), [D3](#source-d3) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | C23 N3096 6.8/6.8.5/6.8.6 permit loops inside loop bodies, with block-local induction variables. break and continue choose their innermost eligible targets; an independently chosen outer exit requires the separate goto construction, not an implicit outer break. | [S6](../profiles/c.md#source-s6) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | The complete C23 iteration/jump forms in N3096 6.8.5-6.8.6 have no exhaustion-only else clause. A flag, final index/condition, helper result or label can distinguish outcomes in application code, but code after a loop is otherwise reached after either exhaustion or break. | [S6](../profiles/c.md#source-s6) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | tooling | External CBMC's inspected loop-contract documentation supplies __CPROVER_loop_invariant, __CPROVER_assigns and __CPROVER_decreases, enabled by explicit goto-instrument transformation. Sound inductive abstraction checks preservation and a decreasing bounded measure for termination; nested-loop havoc can require stronger outer invariants. This is a proof-tool workflow, not ISO C syntax, an automatic proof, or a runtime guarantee; the rolling documentation is not an installed-release qualification. | [D4](#source-d4) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | language | C23 N3096 6.8.6.1 permits jumps to a label in the same function, including backwards and outward jumps. Entering a variably modified identifier's scope from outside is prohibited. Unlike C++, ordinary automatic initializers may be bypassed; the switch example in 6.8.4.2 demonstrates indeterminate state, so jump permission does not imply safe initialization. | [S6](../profiles/c.md#source-s6) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | C23 N3096 6.7.2.1 defines structures with named members in ordered storage. Padding and alignment prevent treating an arbitrary struct as a packed portable wire format; unlike a union, its members coexist. | [S6](../profiles/c.md#source-s6) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | third_party | GLib GVariant supplies heterogeneous positional tuples, including nested (s(ii)) values in the format-string example. This is a dynamically typed library value with a declared format, not an ISO C tuple type; varargs and format/type agreement remain caller obligations. | [D8](#source-d8) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | partial | C23 unions have differently typed overlapping members, but no automatically maintained discriminant. N3096 6.5.2.3 Example 3 uses common initial tag fields to select the meaningful payload. A wrong tag does not become a checked variant access; common-initial-sequence permission has specific visibility/type limits. | [S6](../profiles/c.md#source-s6) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | N3096 6.7.2.2 declares named integer alternatives, with optional fixed underlying type in C23. Enumerators carry no payload. The names are not a guarantee that every runtime enum value equals one listed enumerator. | [S6](../profiles/c.md#source-s6) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | third_party | The inspected GLib GVariant tuple example calls g_variant_get(value, "(s(ii))", &s, &x, &y) to decompose a product into caller-provided variables. This is output-parameter extraction, not a declaration pattern; the example frees the returned string, and formats/output types must agree. | [D8](#source-d8) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | constructible | N3096 6.5.2.3 Example 3 inspects a tagged union's common initial type field, then selects its double payload in nested if statements. This documented structural dispatch is manual: C23 switch itself selects integer constants and supplies neither binding patterns nor checked discriminants. | [S6](../profiles/c.md#source-s6) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | tooling | GCC 15.2 -Wswitch-enum optionally warns about omitted enumerators even with a default label, subject to the documented enum flag exception. This covers enum switch cases, not recursive payload patterns or guards; portable C23 does not require exhaustive switch rejection. | [S6](../profiles/c.md#source-s6), [D17](#source-d17) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | constructible | The tagged-union construction in N3096 6.5.2.3 Example 3 first tests u.n.alltypes == 1, then tests sin(u.nf.doublenode) == 0.0. The second if restricts the successful structural selection; it is explicit control flow, not a pattern-guard grammar or static coverage proof. | [S6](../profiles/c.md#source-s6) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | N3096 6.7.2.1 forbids incomplete by-value members, hence a structure cannot directly contain itself, but explicitly permits a pointer to itself. Recursive families therefore use indirection; allocation, ownership, cycle handling and termination are separate obligations. | [S6](../profiles/c.md#source-s6) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | N3096 6.5.16.1 permits compatible structure value assignment and 6.5.2.3 permits assignment to a modifiable member. A copy followed by selected member writes is available, not a dedicated with-expression. Pointer members remain shared, and assignment does not copy a flexible-array tail (6.7.2.1 Example 3). | [S6](../profiles/c.md#source-s6) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | absent | Within portable C23, the complete selection grammar in N3096 6.8.4 provides if and integer switch labels, not binding-pattern arms or an or-pattern compatibility rule. Multiple case labels can share a body but introduce no alternative payload bindings. This is a core-language boundary, not an ecosystem-wide impossibility claim. The C2y draft's case ranges (N3370) widen label lists but still bind nothing. | [S6](../profiles/c.md#source-s6), [S8](../profiles/c.md#source-s8) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | absent | Portable C23 selection and declaration forms (N3096 6.8.4 and 6.7) have no pattern-decomposition/view protocol. Calling an accessor and testing its result is ordinary explicit code, not an active pattern facility. No claim is made that an external C library could not supply a matching framework. | [S6](../profiles/c.md#source-s6) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | N3096 6.7.6.2 fixes an array object's extent for its lifetime; a constant bound contributes to its type and a variable bound is evaluated under the VLA rules. Indexing starts at zero. An array does not grow by assignment; allocation duration and optional automatic-VLA support remain separate. C2y working draft N3550 adds the _Countof operator and <stdcountof.h> (N3469, renaming N3369 _Lengthof) for an array's element count; not C23. | [S6](../profiles/c.md#source-s6), [S8](../profiles/c.md#source-s8), [S9](../profiles/c.md#source-s9) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | third_party | GLib GArray stores contiguous elements and grows as values are added; its data pointer may move. The data-structures guide gives constant indexing and worst-case linear append, not a fixed growth multiplier. GLib allocation failure normally terminates the process; this is an external dependency, not ISO C realloc automatically becoming a container. | [D9](#source-d9), [D10](#source-d10), [D20](#source-d20) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | third_party | GLib g_bytes_new_from_bytes creates an immutable byte subview with offset + length within the original size. It retains a reference to the parent data; a full-range request may return another reference to the same GBytes. No payload copy or ownership transfer is assumed, but the wrapper/reference must be released and retention can keep larger storage alive. | [D11](#source-d11) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | language | N3096 6.5.2.1 explicitly defines successive indexing of nested arrays, e.g. int x[3][5], with row-major storage and the last index varying fastest. Inner extents determine pointer arithmetic; a pointer-to-pointer is not the same rectangular representation. Each subscript must remain within its actual array. | [S6](../profiles/c.md#source-s6) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | third_party | GLib GSList is a concrete data/next node representation. Traversal is forward; removal frees or unlinks nodes according to the selected API, while payload cleanup is separately supplied to free_full. It is not an intrusive ISO C list or automatic lifetime management. | [D1](#source-d1) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | third_party | GLib GList nodes contain data, next and prev and support both traversal directions. Nodes and payloads have distinct ownership: free_full invokes an explicit payload destroy callback, whereas freeing links alone does not free payloads. No concurrent mutation safety follows from bidirectionality. | [D2](#source-d2) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | platform_api | Linux kernel list_head embeds linkage in the enclosing user structure and uses container_of/list_entry to recover it. list_del unlinks and poisons links but does not release the enclosing allocation. The caller must keep objects alive while linked and use appropriate safe traversal/synchronization. This is the kernel API, not a portable userspace or ISO C dependency. | [D12](#source-d12) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | N3096's array facilities and GLib's data-structure guide were checked; GSequence mutates its tree and GBytes is immutable storage/slicing without a persistent arbitrary-update operation. Neither establishes a persistent sequence with old-version preservation. Next: qualify a concrete C persistent-container provider, including sharing and reclamation, before choosing it for a snapshot consumer. | [S6](../profiles/c.md#source-s6), [D9](#source-d9), [D27](#source-d27), [D28](#source-d28) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | third_party | GLib GHashTable uses hashing with caller-selected hash/equality functions (NULL selects direct pointer hashing/equality). Keys/values are not automatically copied; destroy callbacks determine disposal. Average lookup behavior is not an adversarial collision bound, and ordinary allocation failure is process-fatal. | [D9](#source-d9), [D13](#source-d13), [D20](#source-d20), [D29](#source-d29) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | third_party | GLib GTree is a balanced binary tree whose comparator defines sorted key order; foreach performs ordered traversal. Equal keys are replaced rather than retained as multiple independent keys. This is sorted order, not insertion order, and comparator consistency plus key lifetime remain caller responsibilities. | [D9](#source-d9), [D14](#source-d14) |
| [F04.set](../detail-features/f04.md#f04set) Sets | third_party | GLib g_hash_table_add uses GHashTable as a set by storing the key as its value. Equality is the table's chosen key equality (pointer equality by default), with a compatible hash required. Re-adding an equal key replaces the old stored key; this is not an ordered sequence. | [D13](#source-d13), [D30](#source-d30), [D29](#source-d29) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | third_party | GLib GQueue supplies push_head/push_tail and pop_head/pop_tail over linked head/tail state. Removal returns the payload rather than destroying it automatically; empty-pop handling must follow the selected API. A deque API does not imply contiguous storage or thread-safe access. | [D15](#source-d15) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | third_party | GLib GAsyncQueue documents sorting by priority and push_sorted for an already sorted queue using the same comparator. pop removes the head and blocks if empty; the example's smaller priority value is removed first. These operations lock internally. This is a sorted-queue construction/API, not a heap or an established logarithmic insertion bound. | [D16](#source-d16), [D31](#source-d31), [D32](#source-d32) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | absent | Portable C23 indexing is pointer addition plus dereference (N3096 6.5.2.1/6.5.6), not a checked accessor. Leaving the array or dereferencing its one-past pointer has undefined behavior, not a required exception/trap. Explicit length checks and separately configured diagnostic tools are alternatives, not a language bounds guarantee. | [S6](../profiles/c.md#source-s6) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | third_party | GLib GArray's data pointer can move on growth; removal shifts elements, and remove_index_fast may replace the removed slot with the final element. Retained element addresses/indices therefore require operation-specific revalidation. The C type system supplies no borrow checker or mandatory stale-reference exception; freeing storage ends all such access. | [D10](#source-d10) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | tooling | GCC 15.2 GNU C's [first ... last] = value range initializer repeats the resulting value over inclusive indices; side effects in value occur once, not once per element. This is an explicitly documented GNU extension, not ISO C23 or GNU C++ syntax, and indices must meet its constant-expression rules. | [D18](#source-d18) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | C23 qsort reorders the supplied array (N3096 7.24.5); it specifies neither an auxiliary-memory bound nor rollback after a comparator performs a nonlocal exit. GNU libc's inspected implementation documentation tries merge-sort auxiliary allocation and falls back if allocation fails. In-place names the destination, not zero allocation or transactional failure. | [S6](../profiles/c.md#source-s6), [D21](#source-d21) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | unknown | ISO qsort mutates its input. GLib documents a shallow GArray copy and a separate in-place stable sort, but the inspected pages do not establish one sorted-copy operation's full allocation/failure contract. The GNU GSL sorting route was inaccessible beyond indexed material. Next: inspect its sorted-index/copy contract or a worked copy-then-sort wrapper, including payload aliasing and OOM. | [S6](../profiles/c.md#source-s6), [D10](#source-d10), [D19](#source-d19) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | third_party | GLib g_array_sort explicitly guarantees stable order for equal elements since 2.32; the inspected API page identifies 2.89.4. Its comparator follows qsort-style ordering. The generic guide's historical quicksort description is not used to override this specific guarantee; no zero-allocation or rollback promise is inferred. | [D19](#source-d19) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | partial | C23 qsort permits unspecified ordering among equal elements. N3096 does not prescribe time or auxiliary-memory bounds, so the exact resource-contract part is not a portable guarantee. GNU libc documents attempted auxiliary allocation and a slower fallback, without a bound in that manual section; qsort's name is not proof of a quicksort implementation. | [S6](../profiles/c.md#source-s6), [D21](#source-d21) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | constructible | GNU libc's worked critter example sorts records by strcmp(c1->name, c2->name) inside qsort's comparator. Thus key extraction is performed for each comparison invocation, potentially repeatedly; neither ISO C nor this construction promises once-per-element caching. A decorate/cache alternative needs separate storage and failure qualification. | [D23](#source-d23), [S6](../profiles/c.md#source-s6) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | N3096 7.24.5 requires consistent comparison results defining a total ordering for qsort; the comparator must not modify the array. GNU libc explicitly includes NaNs and forbids address/position-dependent ordering. A naive floating comparison that treats NaN as equal to everything violates that obligation; invalid comparisons have no sorted-result or diagnostic guarantee. | [S6](../profiles/c.md#source-s6), [D21](#source-d21) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | third_party | GLib g_ptr_array_find_with_equal_func returns TRUE and the first matching index, or FALSE with an undefined output index when absent. It uses the supplied element/needle equality callback (NULL means pointer equality). This establishes first/not-found behavior for linear array search; no indexing/hash acceleration or mutation during callbacks is promised. | [D24](#source-d24) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | partial | C23 bsearch requires elements grouped less/equal/greater relative to the key, returns NULL if absent, and may return any duplicate match (N3096 7.24.5). The GNU libc manual confirms a binary-search implementation, but ISO C gives no logarithmic bound and the inspected manual gives no quantitative complexity contract. Do not promote the name to an ISO performance guarantee. | [S6](../profiles/c.md#source-s6), [D22](#source-d22) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | third_party | GLib GTree lower_bound returns the first node whose key is not less, and upper_bound the first greater key; NULL means no such node, not presence of the queried key. Available since 2.68. GTree has unique comparator-equal keys, so this is not an equal-range API over a duplicate-preserving sequence. | [D14](#source-d14), [D25](#source-d25), [D26](#source-d26) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | unknown | N3096's sorting/search APIs and GLib's array/sequence operation listings were inspected. Removal/filter-style operations do not by themselves establish a predicate partition preserving both groups with a stability/allocation contract. No such API was qualified. Next: inspect a named C partition implementation or documented two-output construction before the LOG transform consumer selects it. | [S6](../profiles/c.md#source-s6), [D10](#source-d10), [D28](#source-d28) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | N3096 and GLib sorting/sequence APIs establish sorting/search, not nth/top-k selection with complexity guarantees. The official GNU GSL sorting chapter/index identifies smallest/largest candidates, but the HTML/PDF/manual-source routes did not yield the full inspected contract. Next: read a pinned GSL manual's subset-selection and invalid-k rules; no absence or O(N log k) qualification is claimed here. | [S6](../profiles/c.md#source-s6), [D9](#source-d9), [D28](#source-d28) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | third_party | GLib GHashTable used through repeated g_hash_table_add supplies global equality-based uniqueness; adding an equal key replaces the old stored key, so the later insertion survives (destroy callbacks govern old-key cleanup). This discards sequence ordering and is not adjacent-run compaction or a guarantee to preserve the first occurrence. | [D13](#source-d13), [D30](#source-d30) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | Counted mem operations process arbitrary bytes, including zero; str operations stop at NUL. Their pointer/length conventions distinguish binary use from encoded text, but ordinary char storage does not enforce an encoding or a separate validated-text type. | [D47](#source-d47) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | C char-array/string conventions do not ensure well-formed Unicode. External GLib accepts UTF-8 and supplies explicit g_utf8_validate: FALSE plus an end pointer identifies invalid input; positive-length validation also rejects embedded NUL. That API precondition/validation is not a storage invariant or normalization guarantee. | [D47](#source-d47), [D48](#source-d48) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | third_party | ICU's stable U8_NEXT iterates UTF-8 code points with byte offsets and a caller-supplied length; malformed sequences yield a negative sentinel, not a scalar. U8_NEXT_OR_FFFD substitutes U+FFFD instead. The caller must keep the initial offset within the buffer; neither operation is grapheme iteration. | [D33](#source-d33) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | third_party | ICU character BreakIterator (C ubrk_open or C++ createCharacterInstance) supplies UAX 29 grapheme segmentation, with possible tailoring. ICU 78 names Unicode 17 and CLDR 48; pin that data family and locale for reproducible boundaries. This is an external segmentation operation, not one storage element per perceived character. | [D34](#source-d34), [D35](#source-d35) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | third_party | ICU Normalizer2 APIs explicitly provide NFC, NFD, NFKC and NFKD normalization/quick checks. Storing UTF-8 or UTF-16 alone does not normalize it. The inspected guide is rolling; use a pinned ICU data release and a separate normalization pass when canonical equality is required. | [D36](#source-d36), [D35](#source-d35) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | partial | printf/snprintf insert separately evaluated argument expressions through conversion placeholders. The format grammar does not evaluate arbitrary C source expressions embedded inside the string; literal text is copied and conversions consume arguments. This is standard-library formatting, not native expression interpolation syntax. | [D49](#source-d49), [D50](#source-d50) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | printf/snprintf conversion specifications select type, width and precision; width is a minimum, not a bound. snprintf's size includes the terminator; its nonnegative return is the would-have-written count (>=size means truncation), and negative indicates error. Callers must supply correctly typed arguments and inspect the result. | [D49](#source-d49), [D50](#source-d50) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | third_party | PCRE2's pcre2_match is Perl-style depth-first backtracking with captures/backreferences, not a promised linear-time matcher. Match/heap limits return negative errors; unanchored match counters restart per starting position and JIT has separate memory controls. pcre2_dfa_match is an alternative with different feature/match behavior, not a drop-in complexity cure. | [D51](#source-d51), [D52](#source-d52) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | third_party | GMP 6.3 mpz_import/export explicitly select word count, word size/order, byte endianness and unused nail bits. They serialize unsigned magnitude, not sign or arbitrary struct layout. Export uses caller-capacity storage or allocator-owned output when null; zero exports no words. Caller bounds and GMP's fatal allocation policy still apply. | [D40](#source-d40), [D41](#source-d41) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | partial | GLib g_utf8_substring uses UTF-8 character/code-point offsets, not byte indices or grapheme clusters, and allocates a result freed with g_free. Input must be valid UTF-8 and offsets within the string (end=-1 means remainder). Offset traversal explicitly does not stop at the terminator; do not infer checked invalid-range handling. | [D53](#source-d53), [D54](#source-d54), [D48](#source-d48), [D20](#source-d20) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | strstr searches literal bytes in NUL-terminated strings, returns a pointer to the first matching byte, null when absent, and the original haystack for an empty needle. Pointer differences are byte indices. It performs no Unicode normalization or locale collation. | [D55](#source-d55) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | third_party | GLib g_strsplit removes a literal delimiter, preserves adjacent/trailing empty fields, but maps empty input to an empty vector; max_tokens leaves the remainder in the last token. g_strjoinv inserts separators between fields and joins an empty vector to an empty string. Results allocate and need explicit freeing; normal GLib OOM is fatal. | [D56](#source-d56), [D57](#source-d57), [D20](#source-d20) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | strtol accepts radix 2..36 or auto-base 0; inspect endptr, clear/test errno for ERANGE, and reject unwanted trailing input. strtod accepts decimal/hex and locale radix; no conversion yields zero, overflow/underflow reporting follows math_errhandling. printf precision/locale matter: %a supports exact binary-value text, while default %g is not a universal round-trip format. | [D58](#source-d58), [D59](#source-d59), [S6](../profiles/c.md#source-s6) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | third_party | ICU ucol_open/Collator::createInstance selects a named locale, with strength/options and locale fallback; this is not byte ordering. ICU 78 supplies Unicode 17/CLDR 48 data. Reproducibility requires pinning provider/data/options and checking the resolved locale, not merely recording the requested locale name. | [D37](#source-d37), [D35](#source-d35) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | third_party | ICU named converters expose incremental buffers/flush state and UErrorCode. STOP reports malformed/unmappable input; SUBSTITUTE, SKIP and ESCAPE are different policies. Default substitution is not strict validation (some default-ignorables may be skipped); callers must choose callbacks and handle buffer exhaustion and truncated final sequences. | [D38](#source-d38) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | third_party | libsodium supplies hex and base64 helpers with explicit lengths/capacity. Base64 selects ORIGINAL or URLSAFE, each padded or NO_PADDING. Decoders return 0/-1; ignore sets can permit separators, and an end pointer can permit partial parsing. Require complete consumption (or null end pointer) for full validation; encode sizing includes terminal NUL. | [D39](#source-d39) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | C23 N3096 specifies two's complement; signed char/short/int/long/long long minimum widths are 8/16/16/32/64, not universal exact sizes. intN_t aliases are conditional; _BitInt(N) has implementation-bounded supported widths. Signed arithmetic overflow remains undefined. | [S6](../profiles/c.md#source-s6) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | C23 corresponding unsigned types use binary range 0..2^N-1 and modulo arithmetic; widths track their signed counterparts. uintN_t exact widths are conditional; least-width typedefs and unsigned _BitInt(N) provide distinct alternatives. | [S6](../profiles/c.md#source-s6) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | standard_library | C23 <stdckdint.h> ckd_add/sub/mul return true on unrepresentable mathematical results, false otherwise, and always store the converted result (wrapped on failure). N3096 excludes bool, plain char, enumeration and bit-precise integer types; not a trap or unchanged-destination contract. | [S6](../profiles/c.md#source-s6) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | Unsigned arithmetic is modulo 2^N for the actual operation type. Integer promotions can make narrow unsigned operands operate as signed int; signed overflow is not thereby defined or made modular. | [S6](../profiles/c.md#source-s6) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | tooling | Clang 20.1.0 __builtin_elementwise_add_sat/sub_sat clamp integer scalar/vector results to the representable endpoint. This is a compiler extension (documented as work in progress), not the C23/C++23 core contract; bool/enumeration operands are excluded. No target-independent hardware instruction or performance guarantee is inferred. | [D45](#source-d45) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | third_party | GMP 6.3 mpz_t supplies storage-growing integer arithmetic, not a fixed-width language integer. Storage may remain allocated until explicitly cleared. Allocation failure is fatal under GMP's documented allocator contract; custom allocators cannot recover by returning NULL, longjmp or throwing. Precision is resource-bounded, not unlimited. | [D42](#source-d42), [D43](#source-d43), [D41](#source-d41) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | C23 float/double/long double characteristics are exposed through <float.h>, not universally binary32/64/80. NaN/infinity availability is conditional. __STDC_IEC_60559_BFP__ selects Annex F's IEC 60559 binding; otherwise representation/accuracy latitude remains. Pin implementation, evaluation and rounding modes before relying on exceptional-value behavior. | [S6](../profiles/c.md#source-s6) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | third_party | libmpdec 4.0.1 supplies base-ten arithmetic with explicit precision, exponent limits, rounding mode and status/traps. Its default C trap handler raises SIGFPE; allocation failure has MPD_Malloc_error. Most operations are correctly rounded, but pow/invroot are not guaranteed; allcr additionally controls exp/ln/log10. This is a provider contract, not universal native C support. | [D60](#source-d60) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | third_party | GMP 6.3 mpq_t stores arbitrary-size integer numerator/denominator exactly. Arithmetic expects canonical operands and returns canonical results; assignment/raw component edits may require mpq_canonicalize. Canonical denominators are positive and nonzero. Growth consumes storage and allocation failure terminates under the documented GMP policy. | [D44](#source-d44), [D43](#source-d43), [D41](#source-d41) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | language | C supplies float/double/long double _Complex arithmetic and <complex.h> operations. C23 permits __STDC_NO_COMPLEX__ implementations to omit this facility; Annex G's stronger IEC 60559 behavior is separately conditional. Ordinary floating precision/exception limits still apply. | [D61](#source-d61), [S6](../profiles/c.md#source-s6) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | tooling | GCC 15.2 vector_size exposes typed lanes with a power-of-two multiple-of-element byte size and arithmetic/bitwise operations. Unsupported targets may synthesize narrower modes, so hardware SIMD is not guaranteed. Vector integer operands lack ordinary promotions; out-of-range subscripting and excessive per-lane shifts are undefined. | [D46](#source-d46) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | C23 applies integer promotions. Negative counts or counts >= promoted-left width are undefined. Unsigned left shift is modulo; signed left shift needs nonnegative input and a representable result. Negative signed right shift is implementation-defined, not a portable arithmetic-shift guarantee. | [S6](../profiles/c.md#source-s6) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | <math.h> supplies roots, powers, logarithms and trigonometric families. GNU libc documents domain NaN/EDOM/invalid, overflow/underflow and rounding-sensitive exceptional results. Its general transcendental accuracy is a few-ULP goal with known exceptions/bugs, not universal correct rounding; sqrt/fma have stronger specified cases. These resource/accuracy qualifications are provider-specific. | [D62](#source-d62), [D63](#source-d63), [D64](#source-d64), [D65](#source-d65), [D66](#source-d66) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | N3096's mathematics inventory does not establish a descriptive-statistics contract. Official GSL statistics HTML and Savannah manual-source retrieval both failed; indexed names were not treated as evidence for empty input, accuracy or sample/population behavior. Obtain a readable pinned GSL manual before classifying this candidate; unknown does not mean absent. | [S6](../profiles/c.md#source-s6) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | C23 N3096 represents callable values with typed function pointers, which can be stored, passed and returned; function designators normally convert to pointers. Calling through an incompatible function type is undefined. | [S6](../profiles/c.md#source-s6) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | tooling | Clang 20.1.0 Blocks provides typed anonymous ^ block literals as a compiler/runtime extension, not ISO C23 lambda syntax. | [D67](#source-d67) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | tooling | Clang Blocks captures ordinary automatic variables as const copies at literal evaluation; __block provides shared by-reference storage. Globals/statics remain separately accessible. | [D67](#source-d67) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | tooling | Clang __block variables allow calls to update shared captured storage; copied Blocks share it. Synchronization is explicitly outside the extension specification, and copied pointer values still alias their pointees. | [D67](#source-d67) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | tooling | Block_copy retains a heap Block and needed __block storage beyond the defining call; pair it with Block_release. This does not extend arbitrary raw-pointer pointee lifetimes. Runtime allocation-failure policy was not qualified. | [D67](#source-d67) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | C23 typed callback-pointer parameters/returns support higher-order APIs: signal both accepts and returns a handler pointer. This supplies no implicit captured environment; incompatible indirect calls are undefined. | [S6](../profiles/c.md#source-s6) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | third_party | GObject g_cclosure_new binds user_data as the callback's last argument and a finalization notifier. GClosure combines callback and marshaller with reference-counted lifetime; this is a typed/marshalled provider convention, not arbitrary native argument-position binding. | [D68](#source-d68), [D69](#source-d69) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | C23 call_once constrains executions through a separate once_flag, not the callable type. Clang Blocks and GClosure inspection found copy/invoke or explicit invalidation mechanisms, not a documented consuming invocation type. A pinned C ownership-wrapper contract remains to be found before B6 can rely on at-most-once dispatch; no absence claim. | [S6](../profiles/c.md#source-s6), [D67](#source-d67), [D68](#source-d68) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | partial | C23 setjmp/longjmp saves a restricted return environment, not a first-class copied stack: the originating call must remain active on the same thread. Repeated jumps require that validity; changed nonvolatile locals become indeterminate, exited VLA scopes are hazardous, and resources are not automatically unwound. | [S6](../profiles/c.md#source-s6) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | constructible | The author's C99 c-iterators construction packages state plus a typed next function returning Maybe(T); Nothing denotes exhaustion. Continued exhaustion is an implementer obligation, not enforced by the type. | [D70](#source-d70) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | constructible | Tatham's documented C coroutine macros incrementally return decompressed values by saving a switch-state position. This is explicit state-machine emulation, not retention of an arbitrary call stack; persistent locals need static storage or a separately owned reentrant context, with cleanup supplied by the caller. | [D71](#source-d71) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | constructible | The c-iterators Fibonacci/take/map construction pulls work only when next is demanded. Wrapper and source storage must stay alive; laziness does not remove callback effects. | [D70](#source-d70) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | unknown | Investigated c-iterators/c-iterplus lazy compositions and targeted C/P99 comprehension routes; these establish loops and combinators, not a checked iteration/filter/construction comprehension form. B3 should retain explicit traversal until a concrete macro/provider contract and its expansion/lifetime rules are inspected. Search failure is not absence. | [D70](#source-d70), [D74](#source-d74), [D76](#source-d76) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | third_party | libmill documents typed channel-receive loops whose chr suspends the coroutine until an element arrives. Exhaustion uses an application sentinel (including chdone's repeated terminal value), not a native async-iterator protocol. Ordinary blocking C calls block the process; channels require explicit close and do not own pointed-to payloads. Provider/target compatibility remains unqualified. | [D72](#source-d72) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | third_party | For GIO FileEnumerator, explicit close releases enumeration resources and last-reference destruction closes automatically. Breaking traversal while retaining a reference does neither by itself. close reports success or caller-owned GError and supports cancellation; callers must handle that failure path rather than infer universal C iterator cleanup. | [D73](#source-d73) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | partial | The c-iterators example documents chained lazy operations in one traversal without intermediate element collections. Wrapper state and indirect calls remain; it is no compiler inlining, vectorization or zero-overhead guarantee. | [D70](#source-d70) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | constructible | The shown c-iterators map next pulls one underlying value then transforms it, preserving pull order without a result collection. Repeated next consumes values; wrapper lifetime and any callback allocation remain explicit. | [D70](#source-d70) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | constructible | The illustrative c-iterators filter repeatedly pulls and tests in source order until a match or exhaustion, lazily producing matches. An infinitely rejecting source may never yield; the snippet is a construction, not a packaged API guarantee. | [D70](#source-d70) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | partial | c-iterplus documents fold with an explicit allocated accumulator, a combining callback and caller-freed result. Its implementation/header retrieval failed, so direction, empty-input result and reassociation are not yet qualified. Inspect a pinned fold header before LOG aggregation depends on those rules; do not infer them from the name. | [D74](#source-d74) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | unknown | C23 calls associate arguments positionally; inspected P99 default-position macros and designated-field conventions do not establish selecting function parameters by name. A primary, typed named-call adapter remains unqualified; B3 must retain positional/record-wrapper APIs until such a provider and error contract are checked. | [S6](../profiles/c.md#source-s6), [D75](#source-d75), [D76](#source-d76) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | third_party | P99_CALL_DEFARG supplies omitted positions through defarg macros expanded at each call site; its documented buffer default has calling-block lifetime. The separate DECLARE_DEFARG form requires expressions to resolve in declaration scope. This historical macro toolbox is not core C23 defaults or a qualified current installation. | [D75](#source-d75), [D76](#source-d76), [D78](#source-d78) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | C23 ellipsis permits variable arity, applying default promotions to trailing arguments. va_arg requires an available argument of the expected promoted type (narrow standard exceptions); mismatch is undefined. Each va_start/va_copy requires matching va_end. | [S6](../profiles/c.md#source-s6) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | third_party | libffi ffi_call invokes a function using an existing vector of argument addresses plus prepared signature/ABI metadata. This is runtime ABI marshalling, not C syntax: prep can reject type/ABI descriptions; correctly typed live storage and sufficiently sized/aligned result storage are caller obligations. | [D77](#source-d77) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | Neither C23's positional function-call contract nor inspected P99 omitted-position defaults establishes parameters that must be named at calls. This is an investigated provider gap, not proven absence; B3 requires a concrete named-call declaration/checking contract before relying on keyword-only rejection. | [S6](../profiles/c.md#source-s6), [D76](#source-d76) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | standard_library | C23 div/ldiv/lldiv document paired quotient/remainder results in one returned structure, not distinct multiple return slots. An unrepresentable result is undefined. | [S6](../profiles/c.md#source-s6) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | third_party | GObject declares instance state and class-vtable behavior through G_DECLARE/G_DEFINE type macros and registration. These C structures/macros form a library object system, not an ISO C class construct. | [D79](#source-d79), [D80](#source-d80) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | third_party | GObject initializes instance/class storage and construction properties before constructed hooks. For recoverable initialization failure, GIO GInitable requires init-before-use; g_initable_new returns NULL/GError and unreferences the failed instance. Ordinary GLib allocation failure remains process-fatal, not this error channel. | [D79](#source-d79), [D81](#source-d81), [D20](#source-d20) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | third_party | GObject's private-instance-data pattern keeps representation in the implementation file and exposes access functions. This hides source-level fields from clients; it does not make arbitrary C pointer access memory-safe. | [D80](#source-d80) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | A declared, incomplete struct tag supports pointer-based APIs while the definition remains elsewhere. Clients lacking that definition cannot directly construct its by-value representation; allocation/destruction conventions remain explicit. | [S6](../profiles/c.md#source-s6) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | C23 structure assignment and by-value parameters copy values, including pointer values. Copies can therefore share pointees; independent structure storage does not imply deep ownership or alias isolation. | [S6](../profiles/c.md#source-s6) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | C23 pointer equality distinguishes live object identity from application-defined field equality, with specified subobject/one-past cases. Structures have no built-in structural ==. | [S6](../profiles/c.md#source-s6) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | C23 structure members can contain complete object types, including other structures. Recursive containment needs indirection; incomplete/function members are forbidden except the constrained flexible-array case. | [S6](../profiles/c.md#source-s6) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | third_party | GObject public functions take explicit self pointers; virtual methods dispatch through typed class slots. Receiver-checking wrappers are documented library conventions, not implicit C receivers. | [D80](#source-d80) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | C23 member access designates stored members; GObject computed properties instead use named get/set calls. Neither inspected route qualifies field-like getter/setter syntax. B3 should retain explicit accessors until a concrete C provider's lowering and failure contract is inspected. | [S6](../profiles/c.md#source-s6), [D79](#source-d79) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | third_party | COS separates class definitions, generic declarations and method specializations, allowing behavior to be defined outside the class. This is the historical macro object-system protocol, with its extra link/collect/relink build step, not added ISO C member syntax. | [D83](#source-d83) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | C23 operators impose built-in operand/semantic rules; Clang 20.1 overloadable documents function selection, not operator replacement. No inspected provider establishes user-defined C operator resolution. B3 needs a named extension and ambiguity rules before treating function wrappers as operators. | [S6](../profiles/c.md#source-s6), [D84](#source-d84) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | tooling | Clang 20.1 overloadable selects C functions by C++-like best-overload rules with documented C conversion differences. Mangled names may change in future Clang releases; the manual recommends static inline. This is not portable C23 overloading or a stable plugin ABI. | [D84](#source-d84) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | third_party | COS selects a generic specialization using multiple runtime receivers. Its documented class-pair precedence is asymmetric and totally ordered; the paper leaves around-method precedence undefined. This historical provider mechanism has no newly measured performance or current-toolchain qualification. | [D83](#source-d83) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | C23 [] is defined through pointer/integer subscripting; inspected Interface99 custom operations remain explicit calls. A C provider with user-defined index-read/write syntax was not qualified. B3 must keep an explicit accessor baseline and inspect a specific extension before promising indexer syntax. | [S6](../profiles/c.md#source-s6), [D82](#source-d82) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | third_party | GObject interface structures declare function-pointer operations independently of each registered implementation. Conformance is explicit runtime type/interface registration; the operation table is not itself proof of behavioral laws. | [D79](#source-d79) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | GObject requires interface registration and Interface99 explicit impl generation; matching operations alone does not qualify either route. Automatic structural conformance in a C provider remains unqualified. B4 should retain explicit adapters until declaration-free matching and diagnostics are documented. | [D79](#source-d79), [D82](#source-d82) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | third_party | Interface99 vfuncDefault supplies reusable functions; generated vtables select defaults unless explicit CUSTOM overrides are provided. Defaults may call other interface operations. | [D82](#source-d82) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | third_party | Interface99 binds preexisting C types to an interface using separately supplied functions and impl-generated vtables. Naming/linkage governs collisions; this is explicit adaptation, not universal coherence. | [D82](#source-d82) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | GObject's nominal registrations and Interface99's explicit dictionaries do not establish constraint-driven implicit implementation selection. Such C type-class evidence remains unqualified after those routes. B4 needs a concrete provider's constraint search/overlap contract; explicit dictionaries remain the baseline. | [D79](#source-d79), [D82](#source-d82) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | third_party | Interface99 generates a named vtable per type/interface pair, with internal or external linkage. This restricts local duplicate definitions but supplies no global orphan/overlap checker across independently chosen dictionaries. | [D82](#source-d82) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | tooling | CBMC checks explicitly annotated function pre/postconditions and write/free footprints, then permits separately justified contract substitution. Laws for an abstraction must be encoded in its operations/harness; signatures alone prove nothing. Verification remains relative to the configured program model and bounds, with no proof executed here. | [D85](#source-d85) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | third_party | GObject's documented wrappers test the receiver's interface/type before calling the interface vtable. Runtime registration selects implementations; unchecked user-written callbacks or invalid pointers are not thereby made safe. | [D79](#source-d79), [D86](#source-d86) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | third_party | Interface99 packages void* self with a typed vtable, hiding distinct implementations behind one callable interface. Packaging does not transfer ownership or extend self's lifetime. | [D82](#source-d82) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | third_party | GModule opens separately built modules and resolves symbols after startup on supported dlopen/Windows platforms, with explicit failure handling and close. Calls need correct signatures and module lifetime. Global-constructor use can deadlock; successful loading supplies no compatibility or authority guarantee. | [D88](#source-d88) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | third_party | LV2 Core 18.6 defines a C-linkage descriptor/callback boundary plus URI and minor/micro version rules. Stable same-URI replacements must remain compatible; incompatible changes need a new URI and experimental versions are excepted. This is a specified plugin protocol on a compatible target C ABI, not universal compiler/OS ABI stability. | [D89](#source-d89), [D90](#source-d90) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | third_party | For a live GTypeInstance, test G_TYPE_CHECK_INSTANCE_TYPE before conversion. The CAST macro alone warns on wrong type and still returns a cast pointer; it is not rejection. NULL tests false, and these APIs do not validate forged/dangling addresses. | [D86](#source-d86), [D87](#source-d87) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | tooling | Linux kernel livepatch redirects functions using per-task consistency and stack-safe/kernel-exit transitions. Active old frames can delay switching; changed structure/lock meanings require a safe coordinated transition. This kernel-specific mechanism does not migrate arbitrary live C values or provide portable user-process hot reload. | [D91](#source-d91) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | third_party | GObject class initialization copies the single parent's class structure before child initialization, inheriting callable slots that the child can replace. Instance inheritance follows the registered single-parent type hierarchy. | [D79](#source-d79), [D80](#source-d80) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | Interface99 composes multiple superinterface tables and their default behavior; explicit superinterface selection disambiguates calls. It does not establish multiple inherited stateful class bases; GObject's class hierarchy is single-parent. | [D82](#source-d82), [D79](#source-d79) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | third_party | GObject child class initialization replaces inherited virtual slots with compatible C callback functions; parent chaining is explicit. Derived interface implementations replace selected entries. C callback signatures do not enforce substitutability laws, and unsafe casts bypass their protection. | [D80](#source-d80) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | third_party | Interface99 superinterfaces plus default functions compose reusable behavior without a new stateful class hierarchy. Superinterface calls are explicitly selected; implementers still supply required operations. | [D82](#source-d82) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | third_party | COS forward_message forwards the selector, arguments and return channel to another receiver. Unhandled messages default to ExBadMessage. This documented historical object-system mechanism is distinct from parent-method chaining. | [D83](#source-d83) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | partial | GObject G_TYPE_FLAG_FINAL, documented since 2.70, prevents deriving from a leaf type. It does not provide a permits-list declaring a nonempty closed family of subclasses. | [D92](#source-d92) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | third_party | STC's T/i_key/i_val configuration generates typed containers. Type arguments are supplied to preprocessing; generated declarations, ownership hooks and instantiation names remain the caller's responsibility. | [D93](#source-d93) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | third_party | STC instantiates reusable container-operation definitions for supplied element types through macro configuration and header inclusion. The resulting named C functions are concrete instances, not a first-class polymorphic function value. | [D93](#source-d93) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | C23 auto infers an initialized object's converted expression type; declarator restrictions apply. It does not infer a polymorphic function signature. | [S6](../profiles/c.md#source-s6) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | Investigated C23 auto and STC's explicit type configuration: neither establishes principal/generalized polymorphic inference across definitions. General inference remains unqualified, not declared absent. Consequence: retain explicit API types; next inspect a named C inference extension with a documented generalization rule. | [S6](../profiles/c.md#source-s6), [D93](#source-d93) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | partial | STC's configured i_key/i_val types and comparison, cloning and drop hooks impose requirements on generated operations. This macro-provider construction is checked as expanded C; it is not a separately quantified constraint signature or a proof of hook laws. | [D93](#source-d93) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | partial | C23 _BitInt(constant-expression) and fixed array bounds encode constant values in builtin types. These are restricted constructors, not user-defined value-parameterized templates. | [S6](../profiles/c.md#source-s6) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | Inspected STC type instantiation and Interface99 superinterfaces. Generated container types and explicit superinterface calls do not establish a rule lifting subtype relationships through arbitrary type parameters. Keep conversions explicit; next require a provider's container-variance and alias-safety contract. | [D93](#source-d93), [D82](#source-d82) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | partial | STC permits explicit per-instantiation operation hooks; P99 generic expressions select from supplied alternatives by type or constant choice. These are documented macro constructions, not automatic specialization of an arbitrary polymorphic C function or a machine-code performance guarantee. | [D93](#source-d93), [D94](#source-d94) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | C23 differently tagged or differently scoped structure/union declarations can remain distinct despite equal fields; typedef alone does not create this distinction. | [S6](../profiles/c.md#source-s6) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | C23 compatibility includes corresponding-member checks for same-tag complete aggregate declarations. It does not make arbitrary differently tagged records interchangeable by shape. | [S6](../profiles/c.md#source-s6) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | partial | A C23 union stores alternative member representations without requiring a runtime discriminator. It is not an automatically checked union of independently declared alternatives. | [S6](../profiles/c.md#source-s6) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | partial | Interface99 can declare interface requirements through EXTENDS and invoke inherited operations with VCALL_SUPER. This combines method obligations in a generated named interface; it is not an anonymous intersection of arbitrary C types. | [D82](#source-d82) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | tooling | Clang 20.1 _Nullable/_Nonnull qualifiers document pointer absence/presence for analysis. _Nonnull's type qualifier does not itself make a null argument undefined behavior as the separate nonnull function attribute does. This is provider checking, not mandatory runtime validation of every dereference. | [D95](#source-d95) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | unknown | Deputy checks dependent pointer/union conditions and separately optimizes checks using flow information; Clang documents nullability qualifiers. Neither inspected account establishes guard-driven changes to ordinary C expression types. Keep explicit checked accesses; next inspect a versioned narrowing extension's branch and join rules. | [D97](#source-d97), [D95](#source-d95) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | unknown | Clang nullability annotations and libffi's runtime call descriptions were inspected as alternatives. Annotation diagnostics and caller-supplied ABI/type metadata do not establish sound static/dynamic language regions. Keep FFI validation explicit; next require a gradual-C provider's boundary semantics, not merely dynamic calls. | [D95](#source-d95), [D77](#source-d77) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | Inspected explicit Interface99 superinterfaces and Metalang99 token-list manipulation. Neither documents an open field/alternative row whose remainder is preserved by C typing. Do not substitute code generation for row inference; next qualify a provider's row extension, subtraction and remainder rules. | [D82](#source-d82), [D98](#source-d98) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | Inspected STC's configured element types and Interface99's implementation dictionaries. They establish generated concrete types/methods, but not an implementation-selected abstract type member contract in the inspected APIs. Keep the representation type explicit; next inspect an associated-type provider's projection and equality rules. | [D93](#source-d93), [D82](#source-d82) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | Deputy's checked union selectors and STC's generated parametric families were inspected. Neither establishes constructor-result refinement of generic type indices. Preserve explicit tagged validation; next require a C GADT encoding with checked elimination/equality evidence rather than a payload cast. | [D97](#source-d97), [D93](#source-d93) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | unknown | Metalang99 has higher-order preprocessing metafunctions, while STC accepts explicit concrete type configurations. These do not establish quantification over C type constructors. Keep generated families explicit; next inspect a provider's kind/application checking, not token-level arity alone. | [D98](#source-d98), [D93](#source-d93) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | unknown | P99 selects finite generic expressions; Metalang99 passes preprocessing metafunctions. Neither makes a runtime C value universally callable at multiple type instantiations. Keep explicit callback signatures; next qualify a higher-rank encoding's introduction and elimination rules without unchecked erasure. | [D94](#source-d94), [D98](#source-d98) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | tooling | Deputy's 2006 C extension permits types annotated with bounds or union selectors depending on mutable program values. It inserts runtime checks; trusted-code escape annotations and synchronization assumptions limit the guarantee. This historical extension is not qualified for arbitrary C23 programs. | [D97](#source-d97) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | tooling | Deputy's pointer bounds and discriminated-union annotations constrain values with checked conditions. Runtime instrumentation and trusted escapes are part of its documented model; this establishes specific refinements, not arbitrary decidable predicates or current C23 coverage. | [D97](#source-d97) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | partial | P99_GENERIC_LIT selects a compound literal's type; C23 typeof can recover an expression's type. This computes bounded choices, not a general type-function calculus. | [D94](#source-d94), [S6](../profiles/c.md#source-s6) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | Deputy's bounds checks and Interface99's object dictionaries do not establish static exactly-once use; Clang's inspected consumed-class annotations target a different, C++ mechanism. No qualifying C rule was found through those routes. Resource safety remains explicit; next require alias-aware mandatory-consumption checking. | [D97](#source-d97), [D82](#source-d82), [D95](#source-d95) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | Deputy's soundness argument describes its checker; Frama-C WP discharges ACSL obligations using its simplifier and external provers. Neither inspected boundary supplies checked proof terms as C program values. Treat proofs as external evidence; next require an embedded calculus and explicit trusted kernel. | [D97](#source-d97), [D100](#source-d100) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | tooling | 2LS documents ranking-function and invariant synthesis for C termination analysis, with universal/context-sensitive modes and inferred preconditions. Its README qualifies C89/C99/most C11, not all C23. Analysis can remain inconclusive; it is an external proof route, not totality required of every C function. | [D101](#source-d101) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | tooling | Session C (2012) combines a C messaging API with a Scribble endpoint checker that compares sends, receives, branches and loops with a protocol. The historical provider checks sequences, not just payload types; arbitrary C23 compatibility, network-failure recovery and liveness are not established. | [D99](#source-d99) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | tooling | Clang 20.1 module maps organize C headers as named semantic units; includes can become imports under -fmodules. These provider modules do not imply namespaces, versioning or a stable distributable binary module format. | [D96](#source-d96) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | File-scope static gives internal linkage; private definitions can stay outside public headers. This is linkage/interface control, not a security boundary. | [S6](../profiles/c.md#source-s6) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | partial | C has separate member/tag/ordinary identifier spaces, with member qualification. Clang modules explicitly add no namespace isolation; external API prefixing remains a convention. | [S6](../profiles/c.md#source-s6), [D96](#source-d96) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | language | C translation units compile separately and link through compatible declarations. Headers describe interfaces; the C standard does not standardize a cross-toolchain object ABI. | [S6](../profiles/c.md#source-s6) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | Inspected Clang module maps and STC macro instantiation: named imports and generated containers do not establish modules parameterized by module/interface implementations. Keep dependency injection explicit; next qualify a module-generating provider's interface matching and instantiation identity. | [D96](#source-d96), [D93](#source-d93) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | partial | Header guards prevent repeated inclusion; forward declarations can break representation dependencies between C units. This is a construction, not recursive semantic modules; initialization protocols needing runtime calls remain application-owned. | [D102](#source-d102), [S6](../profiles/c.md#source-s6) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | language | C declarations and incomplete tagged types can be published in headers independently of function bodies and completed private representations. | [S6](../profiles/c.md#source-s6) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | tooling | Splint's historical 3.1.1-1 checker tracks annotated only references: ownership transfer makes the original reference dead, and later use/release is diagnosed. This is an annotation-dependent checked subset, not native C23 affine typing or verified compatibility with arbitrary C23 programs. | [D103](#source-d103) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | third_party | GLib g_steal_pointer returns a pointer's old value and clears that variable to NULL, supporting explicit ownership-transfer conventions. Other aliases are unchanged and the original variable remains usable; this is not static move invalidation. | [D104](#source-d104) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | third_party | GLib GRWLock permits multiple cooperating readers while excluding a writer. Access is dynamically bounded by matching lock/unlock calls; reader-versus-writer priority is unspecified. It neither makes arbitrary pointees immutable nor statically prevents an alias escaping. | [D105](#source-d105) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | third_party | GLib GRWLock writer ownership excludes cooperating readers and writers until unlock. This supplies dynamically exclusive access when every access follows the lock protocol, not a type-system restriction on raw aliases; misuse outside the protocol remains possible. | [D105](#source-d105) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | partial | Splint checks annotated release/use and stack-reference escape cases, but explicitly leaves dependent-reference lifetime guarantees to the programmer. C23 itself makes out-of-lifetime access undefined rather than guaranteeing rejection; these checks do not establish general lifetime safety. | [D103](#source-d103), [S6](../profiles/c.md#source-s6) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | third_party | APR 1.7 pools group allocations and registered cleanups. clear runs cleanups/destroys subpools while retaining pool storage for reuse; destroy releases the pool. Lifetime and escaping pointers are explicit caller obligations; creation/allocation failure follows status and abort-callback contracts. | [D106](#source-d106) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Scalar/pointer and compatible structure/union assignment copy values into a modifiable destination. Pointer copies do not transfer ownership or deep-copy pointees; arrays are not assignable as whole array values. | [S6](../profiles/c.md#source-s6) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | language | C passes argument values, but a pointer parameter can modify a caller-owned object through indirection. Updates occur directly, not through implicit copyback; validity, lifetime and any restrict obligations remain the caller's responsibility. | [S6](../profiles/c.md#source-s6) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | C23 restrict imposes block-scoped obligations on accesses to modified objects, with undefined behavior when violated; const qualifies an access path. These contracts constrain alias use but do not prove exclusivity or prohibit constructing simultaneous aliases. | [S6](../profiles/c.md#source-s6) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | tooling | GCC cleanup supplies local-variable cleanup on ordinary scope exit and, with -fexceptions, exception unwinding. It is not a C23 type destructor; C longjmp restores an execution context without a general resource-unwind contract, so cleanup cannot be assumed for every nonlocal or terminal exit. | [D107](#source-d107), [S6](../profiles/c.md#source-s6) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | tooling | GCC 15.2 cleanup attaches a function to an automatic local and invokes registered cleanups in reverse declaration order on scope exit. It is a compiler extension, not a C23 defer statement; exception unwinding needs -fexceptions. A standard defer is only a draft Technical Specification: ISO/IEC AWI TS 25755 ('Defer, a mechanism for general purpose, lexical scope-based undo') was registered 2025-06-25 at stage 20.00. It is not in C23, and the inspected C2y editor's reports (N3436, N3551, N3686) integrate no defer paper. | [D107](#source-d107), [S11](../profiles/c.md#source-s11), [S8](../profiles/c.md#source-s8), [S9](../profiles/c.md#source-s9), [S10](../profiles/c.md#source-s10) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | tooling | An initialized GCC cleanup local can register work across normal exit and enabled exception unwinding. This is a scoped compiler-hook construction, not a C finally clause; longjmp and process termination are not covered by a universal cleanup guarantee. | [D107](#source-d107), [S6](../profiles/c.md#source-s6) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | third_party | GLib g_autoptr/g_auto/g_autofree pair initialized local resource variables with registered release functions, including early returns. They require supported GCC/Clang cleanup extensions and a suitable cleanup definition; resource ownership safety does not restrict the authority of the resource. | [D108](#source-d108) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | tooling | GCC cleanup ignores the cleanup function's return value and declares behavior undefined if it does not return normally. It therefore provides no secondary-failure aggregation while unwinding; applications must arrange non-escaping cleanup and report recoverable errors separately. | [D107](#source-d107) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | third_party | GIO close_async performs asynchronous output-stream cleanup and reports completion through a callback followed by close_finish; C has a callback protocol here, not a suspending language destructor. Cancellation leaves the stream closed but does not ensure buffered data was written; default implementation may use a worker thread. | [D109](#source-d109), [D110](#source-d110) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | third_party | For GIO output-stream close specifically, cancellation still leaves the stream closed, while data flushing can fail and the backing resource follows its stream-specific close contract. This is not a guarantee of arbitrary thread-cancellation unwinding or cleanup of unrelated resources. | [D110](#source-d110) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | third_party | BDWGC offers conservative tracing for allocations routed through its C allocation API, using recognized roots and transitive pointer reachability. It is a separate collector with port/root-discovery obligations and possible false retention, not automatic management of all ordinary malloc storage by C23. | [D114](#source-d114), [D115](#source-d115), [D116](#source-d116) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | third_party | GLib atomic rc-box acquire/release explicitly maintain a reference count; the last release_full calls a clear function then frees the allocation. Atomic count updates do not synchronize arbitrary payload access, and constructing weak references from the last-release callback can race. | [D111](#source-d111), [D112](#source-d112) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | third_party | BDWGC's mark/sweep can reclaim ordinary strong-reference cycles unreachable from recognized roots; this follows its tracing algorithm, not reference counting. Conservative false roots can retain garbage, and the default finalizer ordering can retain self-reachable finalizable cycles; finalizer variants need separate policy. | [D115](#source-d115), [D117](#source-d117) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | third_party | GObject GWeakRef avoids owning its target and atomically promotes to a strong reference when possible. References clear before dispose; a weak reference established before disposal stays empty if the object is later resurrected. This is a GObject lifetime protocol, not a raw-pointer facility. | [D113](#source-d113) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | third_party | BDWGC 8.2.8 registers finalization callbacks with ordering variants; callbacks are unregistered when queued and can resurrect objects. Timing is collection-dependent and callbacks may never run before exit. Finalizers are therefore not a prompt resource-release or cancellation-cleanup guarantee. | [D117](#source-d117), [D118](#source-d118) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | third_party | BDWGC exposes explicit collection, incremental operation and a heap-size limit. Its 8.2.8 incremental time-limit API is explicitly not a hard pause bound and depends on build/platform support; heap and collector controls do not guarantee process-wide memory or real-time latency bounds. | [D117](#source-d117), [D116](#source-d116) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | third_party | BDWGC's documented non-moving design gives collected objects stable addresses without a per-object pin transition. Keeping an object alive is separate: roots and GC_reachable_here must cover use. The explicit non-moving statement is historical architecture documentation, not verification of every current port or a moving-collector interface. | [D119](#source-d119), [D117](#source-d117) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | C23 supports address-taking, indirection, pointer conversions and constrained pointer arithmetic without automatic lifetime/bounds checking. Invalid indirection, including misalignment or an expired referent, is undefined; permitted address manipulation does not remove type-access or array-bound obligations. | [S6](../profiles/c.md#source-s6) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | language | C23 alignas constrains supported alignment and structure members have specified declaration-order relations, while padding/layout remain implementation-dependent. GCC 15.2 pack pragmas add target-specific packing controls. Matching a foreign layout requires its concrete ABI, not merely equal source declarations or an alignas specifier. | [S6](../profiles/c.md#source-s6), [D122](#source-d122) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | third_party | libffi prepares calls for a supported ABI using explicit argument/result type descriptors and correctly sized/aligned storage. Descriptors must remain alive with their call interface; callers retain pointee lifetime and ownership obligations. ABI-call support neither converts arbitrary types safely nor establishes stable versioned binary compatibility. | [D77](#source-d77), [S6](../profiles/c.md#source-s6) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | third_party | libffi closures create executable callback trampolines on supported targets. The retained call interface/types and application userdata must remain valid; free is allowed only after no thread is executing or can begin the callback, not from inside that callback. Allocation and preparation can fail. | [D77](#source-d77) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | tooling | GCC 15.2 extended asm embeds target instructions with operand constraints, outputs, clobbers and optional goto labels. Correct constraints remain the author's obligation; a memory clobber is a compiler barrier, not a processor speculation fence or portable instruction set. | [D120](#source-d120) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | C23 combines _Atomic types with stdatomic load/store/exchange, strong/weak compare-exchange, fetch operations, fences and atomic_flag. Orders are relaxed, consume, acquire, release, acq_rel and seq_cst, subject to operation constraints. atomic_flag is lock-free; other types expose lock-free queries rather than a universal guarantee. Atomic support is conditional on the implementation. | [S6](../profiles/c.md#source-s6) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | language | C23 volatile expresses observable accesses such as device-register operations, with implementation-defined access details. GCC documents that volatile does not order ordinary memory accesses; it supplies neither atomicity nor inter-thread synchronization, and volatile bit-fields have device-access hazards. | [S6](../profiles/c.md#source-s6), [D121](#source-d121) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | language | C23 permits a freestanding environment without an OS; entry/termination conventions and library availability beyond the required minimum are implementation-defined. This is not a promise that every hosted library, allocator or threading API exists on a bare-metal target. | [S6](../profiles/c.md#source-s6) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | tooling | Clang 20.1 AddressSanitizer identifies specified invalid memory accesses in instrumented execution, with build/runtime coverage requirements and first-error termination. It supplies a diagnostic boundary, not a C23 safe/unsafe type partition, all-path proof, or production security sandbox. | [D123](#source-d123) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | third_party | GLib GVariant supports a maybe-typed value; g_variant_get_maybe returns NULL for Nothing or an owned child variant that the caller must release. This is an explicit dynamically typed library alternative, not a generic C23 Option<T> or compiler-enforced exhaustive branch. | [D128](#source-d128) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | partial | Subversion's documented C convention returns a typed svn_error_t* (NULL success), with successful payloads in output parameters. This supplies a concrete checked-by-caller success/failure protocol, but not one statically tagged Result<T,E> object; failure may leave outputs uninitialized and errors must be cleared. | [D124](#source-d124), [D125](#source-d125) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | standard_library | C23 setjmp/longjmp restores a saved calling environment and returns a nonzero status to the recovery branch. It does not roll back heap or file state or perform C++-style destruction. Jumping to an expired/other-thread environment is undefined; changed non-volatile automatic locals in the target function have indeterminate representations. | [S6](../profiles/c.md#source-s6) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | unknown | C23 setjmp/longjmp transfers an integer status, while Subversion returns svn_error_t chains; neither inspected contract checks propagated exception families at call sites. The libhandler route supplies dynamic operation handlers, not a checked throws set. No qualifying checker was established; before B6 relies on checked propagation, inspect a concrete C23-compatible annotation checker and its indirect-call/FFI boundary. | [S6](../profiles/c.md#source-s6), [D124](#source-d124), [D126](#source-d126) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | third_party | Subversion SVN_ERR evaluates an svn_error_t*-returning call and returns the failure onward; NULL denotes success. It is an explicit library early-return construct, not exception unwinding: local resource cleanup must still be arranged, and failure need not initialize output parameters. | [D124](#source-d124) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | standard_library | C23 abort causes abnormal termination rather than returning a recoverable status; SIGABRT handling has a specified non-returning escape possibility. Buffered-stream cleanup is implementation-defined. Subversion errors instead return to callers. There is no implication that undefined behavior becomes a recoverable panic. | [S6](../profiles/c.md#source-s6), [D124](#source-d124) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | partial | libhandler can suspend at lh_yield and let the selected operation handler resume the captured continuation with a replacement value, including at a recovery point. This is a resumable-effect construction, not a supplied named condition/restart menu. Scoped versus general resumptions have different escape/release obligations; invalid use can be fatal. | [D126](#source-d126), [D127](#source-d127) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | third_party | Subversion svn_error_t stores an error code, message and child error chain. Wrapping preserves causal objects rather than only concatenated text; svn_error_clear releases the chain's pool. Ignoring returned errors leaks resources, and debug locations are not an unconditional release-build promise. | [D125](#source-d125), [D124](#source-d124) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | tooling | CBMC __CPROVER_requires/ensures contracts describe callable pre/postconditions, including output-state relationships. Enforcing checks an implementation; replacement instead assumes the contract after havocking permitted state. Proof requires sound models, assumptions and sufficient unwinding or inductive contracts; this is external analysis, not ordinary C23 runtime enforcement. | [D85](#source-d85), [D130](#source-d130) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | tooling | CBMC loop invariant clauses declare relations over state and are checked for a sound inductive abstraction, paired with assigns and optional decreases. The documented nested-loop example shows that omitting an outer bound admits unwanted havoc states. These annotations do not automatically guard every mutation of a C object. | [D4](#source-d4) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | tooling | CBMC function-signature assigns/frees clauses constrain modeled memory effects. The write frame excludes even temporary writes later restored, and contracts can be checked or assumed during modular replacement. This is a restricted memory-effect contract, not a native C effect row or an automatic model of external I/O. | [D85](#source-d85) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | libhandler exposes dynamic operation forwarding and erased lh_value resumptions; CBMC frame clauses constrain modeled writes. Neither inspected route establishes a checked abstraction over the caller's complete effect set. Consequence: B6 cannot treat generic C callbacks as preserving closed effects; next inspect a named checker with higher-order effect variables and FFI rules. | [D126](#source-d126), [D85](#source-d85) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | third_party | libhandler interprets lh_yield operations through dynamically installed lh_handle definitions. Operation kinds distinguish forwarding, non-resuming, tail/scoped and general zero-or-more-shot resumptions. Captured C stacks and escaping continuations require the provider's lifetime/release discipline; unhandled operations and allocation/invalid-frame failures have fatal paths. | [D126](#source-d126), [D127](#source-d127) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | platform_api | FreeBSD 14.3 cap_rights_limit reduces operations allowed through a descriptor value, e.g. CAP_READ. Rights cannot be expanded through this call; invalid descriptors/rights or missing kernel support fail explicitly. cap_enter is separate: possessing one restricted descriptor does not by itself remove other descriptors or ambient authority. | [D129](#source-d129) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | partial | VeriFast checks that proof-only lemma functions terminate without side effects and supports pure logical functions. That enforced specification subset is not a general purity type for application C. Its trusted axioms/models and documented soundness issues matter; GCC pure/const attributes are optimization promises, not a substitute for this checking. | [D131](#source-d131), [D132](#source-d132), [D134](#source-d134) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | partial | The 2016 ct-verif prototype checks constant-time leakage of optimized LLVM implementations using a two-execution reduction, including public-output-sensitive exceptions to strict constant time. Its C-library case studies establish a specific leakage model, not general confidentiality for arbitrary C23, operating systems or unmodeled hardware channels. | [D133](#source-d133) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | Frama-C WP generates weakest-precondition obligations for ACSL contracts and uses Qed plus external provers/proof assistants. Established properties are relative to the supplied contracts, C memory/arithmetic model, external-function specifications and trusted analysis/prover chain. This overview does not qualify every C23 construct or target. | [D100](#source-d100) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | third_party | libdill's coroutine/go source macros launch stackful computations; the documented TCP/channel calls suspend a coroutine at blocking operations so other coroutines can proceed. This is a provider-specific source-level suspension protocol, not C23 async/await syntax. Declaration/argument restrictions and stack-allocation failure remain significant. | [D136](#source-d136), [D139](#source-d139) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | third_party | GIO GTask/GAsyncResult carries a later value or GError; return_* stores completion and the finish function propagates the result in a callback workflow. The creating main context must keep running. return_on_cancel can deliver cancellation while a worker continues and its eventual result is discarded. | [D135](#source-d135) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | third_party | libdill bundles explicitly own groups of child coroutines. bundle_wait joins normally; closing the bundle cancels and waits for every child to exit. This bounds lifetime when the documented ownership protocol is followed, not through static lexical enforcement: leaking a handle or ignoring cancellation defeats the intended discipline. | [D137](#source-d137), [D138](#source-d138) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | third_party | Closing a libdill coroutine bundle cancels contained coroutines: their blocking calls fail with ECANCELED, and bundle hclose waits for them to exit. User code must observe errors and return; non-yielding or non-cooperating work can prevent completion. This is not rollback of already performed external effects. | [D137](#source-d137), [D136](#source-d136) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | third_party | libdill bundle_wait accepts an absolute millisecond deadline and returns ETIMEDOUT when waiting expires. The documented example separately closes the bundle to cancel remaining workers; timeout alone does not stop them. Blocking operations must receive the intended deadline, and cancellation still depends on cooperative exit. | [D138](#source-d138), [D137](#source-d137) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | partial | GIO GTask carries task data and captures the creating thread-default GMainContext for completion callbacks; chained operations can reuse its context, cancellation and priority. Context dispatch is provided, but mutable task data is not automatically isolated: the documented background-cancellation example requires careful locking/lifetime discipline. | [D135](#source-d135) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | third_party | libdill go creates a coroutine with its own guarded stack (the inspected page specifies 1MB), retaining nested C call frames across cooperative waits. Stack overflow faults; allocation may fail. The coroutine specifier and restricted argument evaluation are required provider conventions, not portable ISO stack-switching semantics. | [D136](#source-d136) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | third_party | libdill chsend uses rendezvous capacity: without a receiver it waits until one arrives or its deadline expires. Thus a slow consumer delays the producer instead of growing an unbounded message buffer. Mismatched byte lengths fail both peers with EMSGSIZE; cancellation/closed channels also fail the send. | [D140](#source-d140), [D139](#source-d139) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | C23 <threads.h> thrd_create starts a shared-address-space thread and synchronizes creation with its entry; join/detach manage lifetime. Creation reports thrd_nomem or thrd_error. Availability is implementation-conditional, and shared memory still needs synchronization rather than becoming isolated by thread creation. | [S6](../profiles/c.md#source-s6) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | third_party | libdill chmake endpoints with chsend/chrecv exchange byte-sized messages between coroutines. Its worked statistics service uses blocking receive and cancellation-aware shutdown. Sender/receiver lengths must agree; close, timeout and cancellation are observable failures. Message ownership/aliasing beyond the copied bytes is an application obligation. | [D139](#source-d139), [D140](#source-d140) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | partial | The libdill tutorial's statistics coroutine owns its counters and updates them only by receiving channel messages from connection coroutines. This is a documented actor-like C construction using rendezvous, not a supplied buffered actor mailbox or framework-enforced memory sandbox; raw shared aliases remain possible. | [D139](#source-d139) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | partial | C23 mtx_t exclusion prevents two cooperating threads from owning the same non-recursive mutex; lock/unlock synchronization orders protected work. It does not prevent an unguarded pointer access or enforce which data a mutex protects. libdill's private-counter example supplies confinement by discipline, not authority or alias enforcement. | [S6](../profiles/c.md#source-s6), [D139](#source-d139) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | C23 <threads.h>, when supported, supplies plain/recursive/timed mutexes and condition variables. Locking synchronizes with prior unlock; condition waits release and reacquire the mutex and may wake spuriously. Initialization/waits can fail; destroying a mutex with waiters or violating ownership requirements is not safe recovery. | [S6](../profiles/c.md#source-s6) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | unknown | VeriFast documents annotated C thread-safety proofs, but its current soundness list includes an unsound mutex lemma, compiler-alias assumptions and other gaps. ThreadSanitizer instead detects exercised races. A precisely excluded, sound C23-safe subset was not established; B4/B6 must bind checker revision, allowed annotations and compiler/model assumptions before claiming exclusion. | [D131](#source-d131), [D132](#source-d132), [D152](#source-d152) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | tooling | GCC/libitm __transaction_atomic composes isolated memory updates; nested transactions merge at outer commit, with closed nesting for explicit cancellation and conflict-triggered restart. Nontransactional conflicting access is still a race. Serial/irrevocable modes and documented progress limits mean this is neither arbitrary I/O rollback nor durable storage. | [D142](#source-d142), [D143](#source-d143) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | tooling | OpenMP 5.2 worksharing-loop constructs distribute iterations of an array/collection loop across the existing thread team, with schedule rules and an implied barrier unless nowait applies. This is compiler/runtime-assisted data parallelism, not a C23 collection method; data dependencies and synchronization remain the programmer's responsibility. | [D141](#source-d141) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | third_party | librdkafka's C API sends messages to Kafka brokers and reports delivery through polling/callbacks with typed errors and configured retries. Acknowledgment, timeout and permanent failure differ; a failed delivery can require ambiguity handling. Broker/client settings and application processing remain outside a guarantee of exactly-once end-to-end effects. | [D144](#source-d144) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | platform_api | systemd v258 supplies process-level recovery relationships: Upholds restarts inactive/failed dependents subject to rate limits; PartOf propagates stop/restart one way; OnFailure starts configured recovery units. These are explicit host policies, not automatic C actor-tree strategies, and direct restart mode can skip failure notifications. | [D150](#source-d150), [D149](#source-d149) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | platform_api | systemd v258 manages C service processes using Restart/RestartSec, StartLimitIntervalSec/Burst and configured rate-limit actions. Explicit stops are not ordinary automatic-restart triggers. TimeoutStopSec governs stop escalation to forced termination unless adjusted by documented modes/extensions; killing a process does not prove application cleanup or state repair. | [D149](#source-d149), [D150](#source-d150) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | unknown | SQLite schema/index persistence and Kafka transactional/idempotent messaging provide durable components, not an inspected C workflow checkpoint/resumption contract. AWS documents durable Standard workflows, but this pass did not establish a version-bound C integration. RX/LOG must not infer recovered call frames; next inspect a concrete C worker/history protocol and crash-between-effect-and-checkpoint behavior. | [D147](#source-d147), [D144](#source-d144), [D151](#source-d151) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | tooling | rr records/replays a Linux process group, including relevant nondeterministic inputs, under its CPU/syscall and outside-shared-memory restrictions; execution is effectively single-core. rr pack preserves needed recorded executable files. Replaying a captured binary is not deterministic replay against arbitrary new C code or a durable workflow protocol. | [D145](#source-d145), [D146](#source-d146) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | third_party | librdkafka enable.idempotence activates producer IDs/epochs and per-partition sequence numbers to suppress duplicate log writes on producer retries; incompatible configuration is rejected. This is enforced protocol identity, not advice. It excludes exactly-once consumer effects and arbitrary application retries/new producer identities; transactional configuration is a separate boundary. | [D144](#source-d144) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | third_party | SQLite documents a transactional 12-step schema/data migration: build a new table, transform/copy rows with INSERT SELECT, reconstruct indexes/triggers/views, validate foreign keys, then commit. Version-specific rename behavior and writable-schema hazards matter. This transforms persistent C application data, not live C objects, pointers or active frames. | [D148](#source-d148) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | systemd restart/rate-limit policies and SQLite FTS5 rebuild are concrete recovery mechanisms, but neither establishes closure and convergence from a specified set of corrupted application states. No self-stabilizing C protocol theorem was qualified. RX must first state fault set, fairness, legitimate states and repair authority, then inspect a matching algorithm proof rather than counting retries. | [D149](#source-d149), [D150](#source-d150), [D147](#source-d147) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | third_party | SQLite FTS5 integrity-check with rank=1 compares an external-content index to its content table and reports SQLITE_CORRUPT_VTAB on discrepancies. The rebuild command reconstructs the index from authoritative content; contentless indexes cannot use it. This named repair requires trustworthy source rows, invocation and resources, not automatic convergence. | [D147](#source-d147) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | C23 constant expressions are translation-time values with restricted operands/operators; evaluated calls, assignments and increments are excluded. constexpr declares constant objects, not C++-style constexpr functions. Required constant contexts must meet representability and expression constraints. | [S6](../profiles/c.md#source-s6) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | language | C23 object-like and function-like macros substitute preprocessing tokens, with argument replacement, stringizing, token pasting and rescanning. Expansion does not establish lexical hygiene or single evaluation of repeated arguments. | [S6](../profiles/c.md#source-s6) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | GNU macro examples explicitly exhibit introduced-name capture. The inspected ZL paper supplies a historical hygienic extended C-like compiler, not a qualified current C23 toolchain. Current compatible hygiene support remains unestablished; check a maintained implementation's binding/capture tests before relying on it. | [D156](#source-d156), [D157](#source-d157) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | tooling | Clang 20.1.0 plugins run AST-consuming FrontendActions during compilation and can install pragma/attribute handlers. This establishes programmable syntax inspection through native compiler extensions; it is not an ISO procedural-macro interface, stable plugin ABI, or hygienic expansion guarantee. | [D154](#source-d154) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | tooling | protobuf-c's documented generator derives C structures, descriptors and init/pack/unpack/free functions from message type declarations in a .proto schema. This is external schema-driven generation, not deriving arbitrary traits from an existing C struct. The inspected 1.3.3 documentation does not qualify current C23 toolchains. | [D180](#source-d180) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | third_party | libgccjit's documented square-function construction builds typed parameters, expressions and blocks, compiles them, then invokes the generated function. Errors prevent successful compilation and the result must outlive use of its code. This C API supplies typed IR staging, not source quotations or proof that generated native code is safe; the inspected 17.0.0 manual is experimental. | [D158](#source-d158), [D159](#source-d159) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | tooling | Clang 20.1.0 enforces bracket-depth limits; Nix can bound the whole compiler builder's elapsed time. Neither a diagnostic backtrace limit nor C's minimum translation capacities is a total macro-expansion-work budget. No portable C23 constexpr-function evaluator is inferred. | [D155](#source-d155), [D153](#source-d153) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | partial | Nix 2.28.8 can isolate a compiler and its native plugins inside a Linux build sandbox: declared filesystem closure and process/network namespaces. Child processes inside it remain possible; fixed-output fetchers retain network access. This is host tooling, not per-plugin language capabilities. | [D153](#source-d153), [D154](#source-d154) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | language | C23 preprocessing #if/#ifdef/#elif/#else selects token groups before ordinary compilation, using macro configuration and supported feature/header tests. Discarded groups are not runtime branches; preprocessing-token/directive validity still matters. | [S6](../profiles/c.md#source-s6) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | third_party | GObject enumerates a registered class's GParamSpec properties at runtime. The caller frees the returned array, not the property specifications inside it. This is opt-in provider metadata, not inspection of every C object, local variable or raw address. | [D183](#source-d183) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | C23 attributes attach tokens and optional structured arguments to declarations or other permitted constructs. Standard attributes include diagnostic-oriented metadata; support is optional and unsupported attributes are ignored. Arbitrary runtime metadata discovery is not implied. | [S6](../profiles/c.md#source-s6) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | third_party | libtcc accepts a runtime C source string, compiles it and exposes global symbols for invocation. This is a native compiler library operating within the embedding process's authority, not a specified safe evaluator for untrusted input; constrain authority externally. Its unversioned manual does not establish complete C23 support. | [D181](#source-d181) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | third_party | GObject obtains registered properties by a runtime string name and returns values through GValue; the caller generally unsets copied values. Property names are runtime data in the provider protocol, not names of arbitrary native struct fields or a mutation of their physical layout. | [D182](#source-d182) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | third_party | protobuf-c generates descriptors and serialization functions from explicit .proto message/enum declarations. Messages require initialization; packing requires a sufficiently sized output buffer and unpacked allocations need matching release. This schema contract does not serialize arbitrary C memory layout. | [D180](#source-d180) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | platform_api | glibc execinfo backtrace captures bounded current-thread return addresses. Its manual warns that inlining, tail-call optimization and frame-pointer elimination affect traces; symbolization may allocate and these routines are not generally async-signal-safe. This is platform stack information, not portable C local-variable inspection. | [D184](#source-d184) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | clangd offers contextual completion/signature help, and Clang RecoveryExpr retains malformed subtrees and some known types. Neither inspected route establishes a missing-expression hole with expected-type/context semantics; RecoveryExpr explicitly has no C++ semantic meaning. Do not equate error recovery with holes. Reopen on a concrete C23 hole-provider example and its feedback contract. | [D160](#source-d160), [D161](#source-d161) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Hosted C23 stdio provides open/read/write/close and remove/rename of files, subject to the host's permissions. Directory operations are supplied separately here by optional libuv uv_fs directory APIs, not by the cited ISO file-stream contract. Neither stdio nor libuv grants a capability sandbox; freestanding availability and OS authority must be qualified. | [S6](../profiles/c.md#source-s6), [D187](#source-d187) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | third_party | libuv 1.x uv_spawn starts an OS child with explicit arguments, environment, working directory and stdio options; uv_process_kill sends a signal. Spawn can fail, quoting and uid/gid support differ on Windows, and handle closure/exit reaping remain explicit. This is an optional C API, not an ISO subprocess or whole-process-tree ownership contract. | [D188](#source-d188), [D189](#source-d189) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | third_party | Optional libuv 1.x supplies TCP streams/listeners and UDP handles using IPv4/IPv6 socket addresses. Operations report negative errors and asynchronous completion; OS networking permissions and reachability still apply. Handles and requests are not automatically lifetime-safe: close callbacks and retained buffer/request storage must complete before reclamation. | [D190](#source-d190), [D191](#source-d191), [D189](#source-d189) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | third_party | libcurl supplies an optional HTTP client through easy or application-driven multi handles; compiled protocol/TLS/resolver backends determine availability. It is not an HTTP server. GNU libmicrohttpd supplies the separate server callback mechanism examined here, with narrower historical-documentation qualification. | [D192](#source-d192), [D193](#source-d193), [D194](#source-d194) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | third_party | cJSON parses an owned tree and emits allocated or caller-buffer JSON. Numbers use double, so large integers need a separate representation; nesting defaults to a configurable 1000. ParseWithLengthOpts with require_null_terminated rejects trailing data that ordinary parsing may ignore. Check parse/print failure, release trees with cJSON_Delete and allocated output with the matching allocator; parsing alone is not schema validation. | [D195](#source-d195) |
| [F30.database](../detail-features/f30.md#f30database) Database access | third_party | Optional SQLite supplies a concrete embedded engine and C/C++ binding; ODBC 3.x supplies a DBMS-neutral API routed by a Driver Manager to separately installed drivers. Neither is guaranteed by an ISO language implementation. An ODBC interface does not imply a particular driver, engine, SQL dialect or isolation capability is present. | [D196](#source-d196), [D197](#source-d197) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | C23 distinguishes calendar time from clock() processor time; clock() is not a wall-independent elapsed clock. N3096 documents optional TIME_MONOTONIC/TIME_ACTIVE bases, not their universal availability. The inspected portable provider alternative is libuv's monotonic clock; GLib adds named-zone civil-time handling. These APIs do not share a guaranteed epoch or time-zone-data revision. | [S6](../profiles/c.md#source-s6), [D198](#source-d198), [D199](#source-d199) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | standard_library | rand/srand repeats a pseudorandom sequence for the same seed; its quality is not a cryptographic contract. Use a separately qualified source such as OpenSSL 3.5 RAND_bytes for secrets, checking its failure result rather than falling back to rand. | [S6](../profiles/c.md#source-s6), [D200](#source-d200) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | third_party | OpenSSL 3.5 libcrypto provides EVP encryption, signatures, digests, MACs and KDFs through loaded providers/property queries. The published maintenance policy lists 3.5 LTS through 2030-04-08. Availability does not qualify an algorithm, key lifecycle, FIPS module, target binary or application as secure; legacy/default/FIPS provider selection and every failure result require deliberate deployment policy. | [D201](#source-d201), [D202](#source-d202) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | third_party | GLib GKeyFile loads INI-like external key/value groups and offers typed getters. get_integer reports absent keys and invalid/out-of-range values through GError; its zero return alone is not validation. Application-required keys, ranges and cross-field constraints must be checked explicitly; loaded configuration does not become a statically valid program record merely by parsing. | [D203](#source-d203), [D204](#source-d204) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | third_party | GLib g_log_structured sends key/value fields and priority/domain/message to an application-selected writer; structured_array accommodates length-delimited binary fields. ERROR-level logging is fatal and aborts. A writer returning UNHANDLED does not automatically invoke fallback writers. This is optional structured logging, not an automatic distributed trace context, durability or redaction guarantee. | [D205](#source-d205) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | third_party | protobuf-c generates C messages with init, packed-size/pack and unpack/free_unpacked APIs; caller buffers or an explicit allocator govern ownership. The inspected generated-code manual is historical 1.3.3. Protobuf's documented binary schema evolution preserves field numbers and reserves deleted ones; incompatible field/type changes and JSON/text conversions require separate review. Wire compatibility is not C struct, ABI or runtime-version compatibility. | [D180](#source-d180), [D206](#source-d206) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | standard_library | Hosted stdio buffers streams. fread/fwrite report complete elements; short fread can mean EOF or error, and a partial element is indeterminate. fflush sends output to the host, not stable storage. fclose flushes and closes even when reporting failure; check both transfer and close results. Text streams can translate representations. | [S6](../profiles/c.md#source-s6) |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | third_party | GLib g_build_filename joins using target filename separators; g_canonicalize_filename makes a caller-owned absolute lexical path, removing dot components without filesystem access. It does not resolve symlinks. Such normalization cannot establish containment against symlinks, mount changes or races; filesystem operations still need an authority policy. | [D207](#source-d207), [D208](#source-d208) |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | platform_api | POSIX/Linux nftw walks preorder by default or postorder with FTW_DEPTH; no sorted sibling order is promised by the inspected interface. FTW_PHYS suppresses symlink following; otherwise the documented traversal avoids reporting a file twice and has ancestor-cycle rules. FTW_DNR/FTW_NS expose unreadable/stat-failed entries. nopenfd limits descriptors; callback return can stop traversal, not make a changing tree a snapshot. | [D209](#source-d209) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | platform_api | POSIX/Linux mkstemp atomically creates a unique O_EXCL file from a mutable XXXXXX template and returns an open descriptor, or -1 with errno. The inspected current contract uses owner-only 0600, subject to umask; historical glibc differed. Closing the descriptor does not supply automatic pathname cleanup: the application must arrange unlinking and handle interruption. This is a platform API, not a universal hosted-C permission contract. | [D210](#source-d210) |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | platform_api | Linux rename atomically replaces an existing target name within its supported filesystem scope; cross-mounted-filesystem moves fail with EXDEV, and NFS failure reporting has caveats. This is not ISO C's implementation-defined existing-target behavior. Atomic visibility is not crash durability: fsync on a file does not persist its containing directory entry, so a deployment-qualified replacement protocol also needs directory synchronization. | [D211](#source-d211), [D212](#source-d212) |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | platform_api | Linux inotify reports file/directory events, not a portable lossless change log. Identical unread events coalesce; queue overflow loses events and signals IN_Q_OVERFLOW. Watches are nonrecursive and new-directory races require scanning; remote network-filesystem and mmap modifications have documented blind spots. Consumers must reconcile/rescan cached state, recreate watches when necessary and close the descriptor to release them. | [D213](#source-d213) |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | partial | GNU libc argp parses options and ARGP_KEY_ARG positionals, composes child parsers and supplies help/usage/error behavior. Default handling may exit unless configured with NO_EXIT/NO_HELP flags. The inspected entry point and callback contract do not establish a complete subcommand dispatch protocol; that part remains unqualified, rather than inferred from parser composition. This is GNU libc, not ISO C. | [D214](#source-d214), [D215](#source-d215) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | third_party | libuv uv_spawn stdio entries map child stdin/stdout/stderr to created pipes or inherited descriptors. Read callbacks own received buffers; write queues retain buffers until completion and expose queued-byte counts, not an automatic application memory bound. Drain stdout/stderr while feeding stdin. Closing pipe/process handles is separate from signaling or waiting for the child; neither implies process-tree cancellation. | [D188](#source-d188), [D216](#source-d216), [D189](#source-d189) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | third_party | libuv uv_tcp_bind plus uv_listen/uv_accept supplies servers; uv_tcp_connect supplies clients. Successful bind does not guarantee listen/connect success. Reads can be partial or zero without EOF, and uv_try_write can write only part; queued write buffers must remain valid until completion callbacks. Keepalive is not an application request deadline. uv_shutdown drains pending writes; uv_close requires callback completion before freeing handle storage. | [D190](#source-d190), [D216](#source-d216), [D189](#source-d189) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | third_party | libuv UDP sends/receives datagrams with sockaddr addresses. An undersized receive buffer sets UV_UDP_PARTIAL and discards the remainder; zero bytes with non-null addr denotes an empty datagram, while zero/null means no data. Sender address storage lasts only through the callback. The application owns receive buffers and must budget send queues; UDP supplies no delivery/retry guarantee. | [D191](#source-d191), [D189](#source-d189) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | third_party | libuv getaddrinfo/getnameinfo delegates to the system resolver; hints constrain address families and results are an addrinfo list for application address selection. Resolver/cache policy is not a portable libuv TTL or ordering guarantee. Free results with uv_freeaddrinfo. uv_cancel can cancel a queued resolver request but fails once executing; retain request memory through its eventual callback. | [D217](#source-d217), [D218](#source-d218) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | third_party | libcurl CURLU parses URLs and exposes scheme, host, port, path and query; URLENCODE/URLDECODE are explicit flags, and APPENDQUERY joins query text while optionally encoding it. Returned strings need curl_free and the handle needs cleanup. Syntactic acceptance and relative resolution do not authorize the destination; redirect, scheme, resolved-address and credential policy require separate checks. | [D219](#source-d219), [D220](#source-d220) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | third_party | libcurl HTTPS uses its selected TLS backend. Certificate-chain and hostname verification are enabled by default; trust sources differ (Schannel native Windows store, optional Apple SecTrust, or configured CA files/other backend stores). SSLVERSION sets the range; its default minimum became TLS 1.2 in 8.16, subject to stricter backend policy. Build roots, backend, version and verification overrides must be qualified. | [D221](#source-d221), [D222](#source-d222) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | third_party | libcurl easy_perform or multi transfers issue HTTP requests; CURLINFO_RESPONSE_CODE returns the received status (zero before any response), HEADERFUNCTION receives complete non-NUL header lines and WRITEFUNCTION receives body chunks. Intermediate/authentication response headers also appear. HTTP/1, HTTP/2 and HTTP/3 availability is a build/backend question; a completed transfer is not necessarily successful. | [D192](#source-d192), [D193](#source-d193), [D223](#source-d223), [D224](#source-d224), [D225](#source-d225) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | partial | The indexed GNU libmicrohttpd reference documents MHD_start_daemon and an application callback handling URI/method and constructing status/responses. CONNECTION_MEMORY_LIMIT defaults to 32 KiB per connection; CONNECTION_LIMIT and inactivity TIMEOUT are configurable (timeout defaults to zero). NOTIFY_COMPLETED permits request cleanup, not notifications for never-presented requests. Full-page/PDF retrieval failed; current production/security release qualification remains unverified. | [D194](#source-d194) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | third_party | libcurl READFUNCTION supplies upload chunks and WRITEFUNCTION consumes received chunks; callback pause/abort codes control progress. A premature upload EOF can leave the peer waiting. Pause is not a byte cap: the manual's 10 MB multiplexed-buffer example assumes the default flow-control window; larger windows (64 MB example) and automatic decompression can retain more data. Remove active multi handles before easy cleanup; multi cleanup does not replace per-easy cleanup. | [D226](#source-d226), [D225](#source-d225), [D227](#source-d227), [D193](#source-d193) |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | third_party | libcurl reuses easy-handle connections or a multi handle's pool across its concurrent transfers. Completion drains through callbacks; abandoning an incomplete body by removing its handle can force connection closure rather than reuse. MAXAGE_CONN defaults to rejecting reuse after 118 idle seconds, not a scheduled eviction deadline. The application drives multi progress and must bound concurrent handles/retained bodies. | [D192](#source-d192), [D193](#source-d193), [D228](#source-d228), [D229](#source-d229), [D230](#source-d230) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | third_party | libcurl CONNECTTIMEOUT bounds DNS/connect/handshake and defaults to 300 seconds; TIMEOUT bounds the total transfer, including headers/body and multi queue time, but defaults to zero (unlimited). These are not independent header/body deadlines. Low-speed limits are an alternative but paused transfers are exempt. Multi removal halts that transfer; synchronous resolver backends can still block progress and cancellation is not server-side rollback. | [D231](#source-d231), [D232](#source-d232), [D227](#source-d227), [D193](#source-d193), [D228](#source-d228) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | third_party | libcurl FOLLOWLOCATION is off by default. Its configured modes (expanded in 8.13) control custom-method handling; POST may become GET for 301/302/303 unless overridden. Redirect protocols and hop counts can be restricted. Authorization/explicit Cookie forwarding is host-limited by default, but other custom headers can leak; UNRESTRICTED_AUTH relaxes protection. Protocol acceptance is not a destination allowlist or DNS-rebinding defense. | [D220](#source-d220) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | third_party | libcurl's opt-in cookie engine applies domain/path matching; COOKIEFILE loads a jar, COOKIEJAR writes at cleanup. Missing input files can be ignored; jar write failure is only diagnosable through verbose/debug output, not a cleanup error result. Super-cookie rejection requires PSL support; secure localhost is a special case. Persistence permissions and browser-like privacy/consent policy remain application/deployment concerns. | [D233](#source-d233), [D234](#source-d234), [D235](#source-d235) |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | third_party | libcurl supplies a ws/wss client via HTTP/1 upgrade, callback or connect-only APIs; frames may arrive in pieces and messages may span frames. Applications must bound reassembly. ws_send reports partial consumption and must be retried; callback-context sending can block. Control frames are limited to 125 bytes; close-frame handling/connection cleanup is distinct from abandoning a handle. No server or extension support is inferred. | [D236](#source-d236), [D237](#source-d237), [D193](#source-d193) |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | third_party | libcsv's C API incrementally calls field/row callbacks and emits quoted fields with csv_write/csv_fwrite; delimiter/quote and whitespace/terminator policies are configurable. Default parsing is permissive. CSV_STRICT plus CSV_STRICT_FINI is needed to reject an unfinished quoted field at EOF. Check processed byte counts/errors and call fini/free; column counts and field/row memory budgets remain application policy. | [D238](#source-d238) |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | third_party | libxml2 offers tree and push/SAX parsing. NOENT enables entity substitution and external loads; NO_XXE (2.13+) disables external DTD/entity loading. DTD validation is unsafe for untrusted input; NONET alone is insufficient, especially after built-in network clients were removed in 2.15. The parser amplification factor defaults to 5, not an absolute input/memory/time quota; custom loaders remain authority-bearing. | [D239](#source-d239) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | third_party | tomlc17's upstream README documents TOML 1.1 parsing into typed table/array/string/int64 and other value nodes. Check result.ok/errmsg, validate requested node types and release with toml_free. The earlier tomlc99 repository explicitly points to this replacement. This is a rolling optional C17 provider (with documented C99/C++ compatibility), not a standard library or a qualified TOML emitter. | [D240](#source-d240) |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | third_party | zlib 1.3.1 deflate/inflate streams support zlib, raw DEFLATE and gzip wrappers through Init2 options. Caller-provided avail_in/avail_out bounds each call, not total decompressed output or CPU; the application must enforce cumulative budgets. Handle DATA/MEM/STREAM errors, finish streams and call End to free state. inflate stops at one gzip member; concatenated members require explicit reset/continued processing. | [D241](#source-d241) |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | third_party | libarchive's C API reads entries, writes streaming archives and can extract through archive_write_disk. SECURE_NOABSOLUTEPATHS, SECURE_NODOTDOT and SECURE_SYMLINKS are opt-in; default extraction can overwrite existing objects and does not enable those guards. SAFE_WRITES stages individual files but is not a whole-archive transaction. Count entries/output bytes and restrict filesystem authority separately; secure flags do not establish a decompression/time sandbox. | [D242](#source-d242), [D243](#source-d243) |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | third_party | ODBC 3.x exposes driver-neutral connection/query workflows; SQLBindParameter, SQLExecDirect or SQLPrepare/SQLExecute reach a DBMS-specific driver through a Driver Manager. Drivers implement their engine's capabilities rather than acquiring missing features from ODBC. Driver installation, connection credentials, result/diagnostic handling and provider-specific transaction/cancellation semantics remain separate qualifications. | [D197](#source-d197), [D244](#source-d244) |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | third_party | SQLite 3 is an optional in-process engine with open/prepare/bind/step/finalize/close C/C++ APIs. Query sqlite3_libversion/sourceid rather than infer the loaded engine from headers. It admits multiple readers but one writer; journal/thread/build choices matter. Unfinalized statements can make close return BUSY and leave the connection open; close_v2 defers deallocation until children finish. | [D196](#source-d196), [D245](#source-d245), [D246](#source-d246), [D247](#source-d247) |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | third_party | SQLite BEGIN/COMMIT/ROLLBACK has deferred/immediate/exclusive modes; COMMIT can return BUSY while leaving the transaction active. Separate connections are serializable except shared-cache plus read_uncommitted; WAL readers see snapshots. interrupt acts at the earliest opportunity and may lose a race with completion; interrupted INSERT/UPDATE/DELETE inside an explicit transaction rolls that transaction back. Journal OFF invalidates normal rollback assumptions. | [D247](#source-d247), [D248](#source-d248), [D249](#source-d249) |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | third_party | libuv uv_hrtime returns nanoseconds from an arbitrary past point and is independent of time-of-day drift; nanosecond units do not promise that resolution. uv_clock_gettime's monotonic choice (since 1.45) is nondecreasing. The inspected API does not bind suspend accounting or a portable cross-process epoch; qualify the target clock before using timestamps across suspension or processes. | [D198](#source-d198) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | third_party | GLib GTimeZone accepts named identifiers from Unix zoneinfo or Windows mappings; new_identifier (2.68+) returns NULL for invalid identifiers. GDateTime.new constructs civil time: a gap rounds forward to the next existing time and a fold chooses standard time; out-of-range fields return NULL. Lower-level find_interval can detect missing intervals. The host database revision is not fixed by GLib's API version and must be recorded separately. | [D199](#source-d199), [D250](#source-d250), [D251](#source-d251) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | third_party | OpenSSL 3.5 RAND_bytes/RAND_priv_bytes provide CSPRNG bytes, with context/provider selection in the _ex forms and separate private DRBG by default. Supported major targets seed from OS entropy; absent/failed entropy puts the generator in an error state. Check 1 for success, -1 for unsupported method, or 0 for failure; never substitute simulation PRNG output silently. | [D200](#source-d200) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | third_party | zlib 1.3.1 supplies CRC32/Adler32 running checksums; OpenSSL 3.5 EVP fetch/Init/Update/Final supplies cryptographic digests such as SHA-256. Fetch may return NULL and digest operations report failure; updating/finalizing after failed initialization is invalid. A checksum detects accidental corruption, and an unkeyed digest does not authenticate a sender or implement password hashing; MAC/KDF APIs are separate. | [D241](#source-d241), [D252](#source-d252), [D201](#source-d201) |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | partial | prometheus-client-c exposes C11/POSIX counter, gauge and histogram collectors and registries; optional libpromhttp exports through libmicrohttpd. Counter APIs bind label-key/value counts and nonnegative increments, reporting errors. Each label combination creates a separate time series with resource cost; application policy must bound cardinality. The repository was archived 2026-06-17, so mechanism evidence does not qualify it as a currently maintained production dependency. | [D253](#source-d253), [D254](#source-d254), [D255](#source-d255) |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Conan 2.33 resolves a dependency graph from recipes, profiles, settings and options, then installs matching binaries or builds according to policy. It supports C/C++ packages; this is an external provider, not an ISO-mandated universal resolver. Unavailable packages or incompatible settings can fail installation. | [D163](#source-d163) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | Conan 2.33 lockfiles record selected dependency versions and recipe revisions. Strict resolution rejects missing requirements; conditional configurations need their own captured coverage or a merged lock. Partial locks intentionally relax this. This replays recipe resolution, not all binary revisions, compiler inputs or bit-identical outputs. | [D162](#source-d162) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | CMake 4.4.4 add_subdirectory processes related source directories in a shared configured build, with selectable binary directories. This is explicit target/build organization, not automatic dependency version unification, lockfile resolution or a language-level package workspace. | [D168](#source-d168) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | tooling | Reproducible Builds guidance requires fixed source, build instructions and toolchain/environment, then byte-identical artifact comparison. Control timestamps, archive order/ownership/permissions and other embedded environment data; SOURCE_DATE_EPOCH only helps cooperating tools. Conan locks or compiler-cache hits alone do not establish reproducibility. | [D164](#source-d164), [D165](#source-d165), [D166](#source-d166) |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | Nix 2.28.8 requires trusted signatures for non-content-addressed imported store paths by default; content-addressed objects use their content identity. Trusted-store overrides and key configuration affect this boundary. Integrity establishes trusted bytes, not harmless compiler plugins or dependency behavior. | [D153](#source-d153) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | partial | Conan --no-remote resolves only from the cache; missing inputs fail, but arbitrary recipes may still access the network. A Nix ordinary Linux sandbox denies build-process networking once inputs are present; fixed-output fetchers are an exception. Fully offline operation therefore needs both cached inputs and an externally enforced network policy. | [D163](#source-d163), [D153](#source-d153) |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | tooling | Conan 2.33's experimental audit scan checks known advisory matches for the configured dependency graph, including transitive dependencies and selected build/host contexts. Audit list does not traverse transitive dependencies. Provider coverage, names/versions and severity policy bound the result; a clean report is not proof of no vulnerability. | [D167](#source-d167) |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | tooling | Nix's enabled Linux build sandbox exposes declared store dependencies and configured paths, with private namespaces. Disable fallback when sandbox creation must fail closed. Fixed-output network access and administrator-configured extra paths are explicit exceptions; ordinary builds outside Nix gain no such protection. | [D153](#source-d153) |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | clang-format 20.1.0 formats C/C++ using predefined styles or .clang-format configuration, including selected ranges or files. Pin the formatter version and configuration for repeatable formatting; ISO C supplies no single canonical layout. | [D171](#source-d171) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | tooling | GCC 15.2 diagnostics detect selected non-type issues such as suspicious constructs, unused values and format misuse. Warning sets and optimization affect coverage; -Wall is not every warning and silence is not a proof of defined behavior. The inherited runtime-UBSan observation is not substituted for static linting. | [D5](#source-d5) |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | CMake/CTest 4.4.4 registers named executable tests via add_test with testing enabled, lists the resulting test set using --show-only=json-v1, and executes/selects tests with result reporting. Registration or framework adapters provide discovery; CTest does not discover arbitrary source functions by itself. | [D178](#source-d178), [D179](#source-d179) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | tooling | theft supplies C property tests with generated inputs and shrinking/auto-shrinking; an optional fork/timeout mode can isolate crashing cases for reduction. Generator and shrinker choices determine the explored domain and reduced counterexample, not exhaustive correctness or a globally minimal failure. | [D185](#source-d185) |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | tooling | LLVM 20.1.0 libFuzzer uses execution coverage to mutate a corpus and exercise an LLVMFuzzerTestOneInput harness; sanitizer instrumentation can expose failures. Inputs, state reset, termination/resource limits and reproducibility remain harness responsibilities. Found counterexamples are evidence; unexplored paths remain unproved. | [D172](#source-d172) |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | tooling | GDB supports breakpoints/watchpoints and execution control, with source/variable inspection when target debug information permits. Optimized code can reorder execution or eliminate variables and frames; source-level fidelity is not guaranteed. This is an external debugger, not a language introspection privilege. | [D169](#source-d169), [D170](#source-d170) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | tooling | Valgrind Massif measures heap usage with allocation-site trees for malloc/new and optional stack profiling. Its snapshots and modeled allocator overhead are instrumented resource measurements, not native wall-clock benchmarks or exact internal allocator accounting. Platform/tool support and workload selection remain prerequisites. | [D175](#source-d175) |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | clangd supplies C/C++ Language Server Protocol completion, navigation, hover and diagnostics. Accurate compile commands and index state matter; some template diagnostics and macro/disabled-code rename cases are limited. This is a supported editor service, not a promise that every client exposes every capability. | [D174](#source-d174), [D160](#source-d160) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | partial | GCC 15.2.0 emits SARIF 2.1.0 diagnostics; the schema defines rule identifiers and line/column units and boundaries. Consumers must read columnKind and compiler version, not parse localized prose. Legacy GCC JSON is deprecated; a unique stable identifier for every error across compiler releases was not established. | [D176](#source-d176), [D177](#source-d177) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | ccache 4.11.3 reuses compilation outputs using hashes of tracked compiler/options, source and include/preprocessor inputs; invalidation is bounded to those inputs. Direct mode cannot detect a newly appearing header that was previously unused, and depend mode with -MMD ignores system-header changes. It is translation-unit result caching, not guaranteed subexpression recompilation. Sloppiness options can omit additional dependencies and yield stale results; no speedup is asserted. | [D173](#source-d173) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | PicoC's documented -i workflow evaluates interactive C-like declarations/statements and exposes an explicit delete extension for redefinition. This establishes a provider exploration workflow, not a conforming C23 interpreter; its rolling README uses historical v2.1 examples and platform-defined library exposure. | [D186](#source-d186) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | Clang 20.1.0 can lower C to target assembly, machine-code objects and linked native images before execution. Its C23 mode is an implementation mode, not a promise of every C23 feature or target. The inspected pipeline is the GCC-compatible driver on POSIX-like targets; target runtimes and linker remain required. | [D256](#source-d256), [D155](#source-d155) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | tooling | TinyCC 0.9.27 documents tcc -run and libtcc compiling C source into executable memory during the host process. This is native compilation at run time, not source interpretation. The historical manual covers ANSI C and most C99, not full C23 or every modern host. | [D181](#source-d181) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | tooling | Clang 20.1.0 can emit LLVM bitcode; lli 20.1.0 executes it via JIT or interpreter. This is a defined implementation IR/runtime boundary, not a language-standard VM or portable sandbox. lli runs host-architecture input; changing a target triple does not make it an emulator. | [D256](#source-d256), [D258](#source-d258) |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | tooling | Emscripten's inspected 6.0.12-git development documentation maps emcc/em++ builds to Wasm with JavaScript host glue or standalone WASI output. Standalone modules require _start or _initialize before other calls. Target libraries must be rebuilt; browser/Node/WASI host services and configuration constrain deployment. Native dependencies are not automatically portable. | [D259](#source-d259) |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | tooling | Clang 20.1.0 selects a target using -target plus CPU/FPU/ABI options, with target headers, libraries, binutils and sysroot supplied separately. Host compilation can therefore produce another target's artifacts. A successful build does not qualify execution, ABI compatibility, device services or performance on that target. | [D257](#source-d257) |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | tooling | GCC 15.2 -static avoids shared-library linkage where supported; -static-pie additionally permits supported static PIE deployment without a dynamic linker. Required runtime code must still be linked or supplied. Even -nostdlib can leave compiler-generated memory routines/libgcc needs; target OS, startup and ABI requirements remain. | [D260](#source-d260) |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | tooling | TinyCC 0.9.27's libtcc embeds a C compiler in another application: compile a C string, then access generated global functions or variables. It operates inside the host process, not an isolated sandbox. This historical ANSI-C/mostly-C99 witness does not establish a fully C23-capable embedded implementation. | [D181](#source-d181) |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | platform_api | Microsoft's documented Windows x64 ABI and C DLL interface provide a concrete callable C boundary: prescribed argument/return registers, stack rules and DLL exports/imports. The shared C/C++ header uses C linkage for C++ clients. This target-specific ABI is not a universal ISO C binary format; layout and ownership contracts still matter. | [D261](#source-d261), [D262](#source-d262) |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | tooling | Clang 20.1.0 supports OpenMP target offloading to NVIDIA/AMD GPUs with the relevant compiler/runtime target support. CUDA-device restrictions include unsupported cancellation, trivial-type-only user reductions and sequential inner parallel regions. Data-sharing mode changes programmer obligations. This is a supported offload subset, not migration of arbitrary host code or a speed guarantee. | [D263](#source-d263) |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | tooling | LLVM 20.1.0 lli -force-interpreter=true evaluates LLVM bitcode without JIT native compilation, providing an IR interpretation route for Clang-generated input. Source-to-IR translation is still needed. It is host-architecture execution, not arbitrary target emulation; external libraries and target-dependent operations remain constraints. | [D258](#source-d258) |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | partial | clangd supplies semantic rename and diagnostics; the beta MCP Language Server exposes rename_symbol and diagnostics separately for C/C++. Some editors preview rename edits, but the inspected integration does not enforce validation before acceptance. Macro/template/index limitations prevent treating these tools as an automatically sound project-wide edit transaction. | [D160](#source-d160), [D274](#source-d274) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | partial | LSP 3.17 combines version-addressed TextDocumentEdit with negotiated WorkspaceEdit failure handling. A transactional client promises all-or-none application; textOnlyTransactional excludes resource operations, abort retains earlier operations, and undo is best effort. These are concrete protocol contracts, but no inspected C/C++ client configuration establishes atomic expected-state application end to end. | [D264](#source-d264), [D265](#source-d265) |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | partial | clangd symbolInfo separates display name/container from a clang USR and opaque symbol ID. libclang USRs identify entities across translation units rather than merely matching display names. The inspected API does not establish identity continuity through arbitrary rename, move, signature or compiler-version changes; such cross-edit stability needs qualification. | [D266](#source-d266), [D267](#source-d267) |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | partial | The tang-hi clangd MCP bridge accepts reference/context limits; inspected analyzer loops stop at the requested result count. Returned lists have no explicit completeness/truncation envelope in these paths, and upstream LSP queries occur before truncation. Thus bounded returned references are not complete context, a byte/token bound, or bounded query work. | [D268](#source-d268), [D269](#source-d269), [D270](#source-d270) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | tooling | VS Code's inspected agent host documentation separates tool proposals from configured approval: Manual permissions consult tool/URL/terminal rules, and individual tools can require confirmation. This can govern C/C++ MCP workflows. Allow-all/Autopilot bypass prompts; approval is distinct from sandboxing, and terminal command matching is explicitly not a security boundary. | [D271](#source-d271), [D269](#source-d269) |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | tooling | Multi-SWE-bench provides a concrete C/C++ patch-evaluation workflow: patch JSONL plus dataset/environment configuration feed a containerized harness that emits final_report.json and logs. A proposed patch can carry these rerun inputs and results. Retain exact dataset/image/configuration revisions; reports are test evidence, not proofs, and fuzzy patch overrides change the evaluated procedure. | [D273](#source-d273) |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | partial | LSP 3.17 TextDocumentEdit supplies a document version for clients to check before applying edits; clangd can force diagnostics for a specified document revision. These provide local freshness mechanisms, not a demonstrated whole-workspace acceptance gate. Neither inspected contract binds evidence to all headers, generated files, compiler flags or external dependencies. | [D265](#source-d265), [D266](#source-d266) |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | tooling | The experimental schuay clangd MCP bridge explicitly connects Claude or Gemini through MCP to the same LSP-backed C/C++ tools. Its agent-facing tool contract is therefore not intrinsically one model vendor's API. Pin the bridge and clangd configuration; model-neutral transport does not imply equal model quality, complete indexing or stable experimental APIs. | [D275](#source-d275) |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | tooling | Multi-SWE-bench's inspected 2025 study reports controlled C issue-repair evaluation with test-based resolved rates and per-issue costs. For MagentLess/Claude-3.5-Sonnet, Tables 4 and 8 report 1.56% resolved and $0.1856 average cost for C. These are historical benchmark/configuration results, not current prices, local reproduction or evidence that C syntax causes better agent performance. | [D272](#source-d272) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No tested bounded recovery contract was established for the inspected C/C++ derived tooling state. clangd documents background-index crashes that can recur after restart; the MCP bridge's canned-response tests do not qualify corrupted-index recovery. A separate fixed-release serialization/background-index test-source route was unavailable. Inspect fault-injection recovery-to-clean-state evidence before relying on recovery; this is not ecosystem-wide absence. | [D276](#source-d276), [D275](#source-d275) |

## Source D1

[GLib singly linked lists](https://docs.gtk.org/glib/struct.SList.html)

Inspected: GSList data/next representation and allocation/removal/free_full ownership contracts.

Limits: Targeted documentary review; no new execution.

## Source D2

[GLib doubly linked lists](https://docs.gtk.org/glib/struct.List.html)

Inspected: GList data/next/prev representation and node versus payload cleanup.

Limits: Targeted documentary review; no new execution.

## Source D3

[Clang 20.1.0 attribute reference: musttail](https://releases.llvm.org/20.1.0/tools/clang/docs/AttributeReference.html#musttail)

Inspected: musttail return-call guarantee, matching signatures/calling conventions, non-variadic restriction, trivial destruction and ended local lifetimes.

Limits: Compiler extension, not ISO C; selected documented contract, no target/compiler execution.

## Source D4

[CBMC loop contracts and worked loop constructions](https://diffblue.github.io/cbmc/contracts-loops.html)

Inspected: 2026-10-03 rolling documentation: binary-search invariant/decreases proof, array-wipe indexed for traversal, --apply-loop-contracts and nested-loop abstraction counterexample.

Limits: External verification tooling; examples and contract transformation, not a proof of arbitrary C programs or a pinned installed CBMC release.

## Source D5

[GCC 15.2 warning options: uninitialized paths](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Warning-Options.html)

Inspected: -Wuninitialized, -Wmaybe-uninitialized and -Werror; branch-path examples, optional diagnostics, optimization/version dependence and eliminated-use limitations.

Limits: Optional compiler analysis is not mandatory language definite assignment or complete detection; no execution.

## Source D6

[C++ Core Guidelines ES.76: forward exit from nested loops](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#es76-avoid-goto)

Inspected: 2026-06-14 living edition, ES.76 nested indexed loops and goto finished after the nest; ES.77 distinguishes loop and switch breaks.

Limits: Primary design guidance, not ISO C authority. The shown nested-for/goto construction uses the common C99-and-later subset; C legality and scope limits are separately checked against N3096 6.8.5-6.8.6.

## Source D7

[ISO C publication identity](https://www.iso.org/standard/82075.html)

Inspected: ISO/IEC 9899:2024 publication identity checked on 2026-10-03.

Limits: Bibliographic metadata only; inspected semantic text is public working draft N3096, not purchased final text.

## Source D8

[GLib GVariant format strings: tuple construction/extraction](https://docs.gtk.org/glib/gvariant-format-strings.html)

Inspected: Tuple section, nested (s(ii)) g_variant_new/get example, output argument types and returned-string freeing.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D9

[GLib data structures guide](https://docs.gtk.org/glib/data-structures.html)

Inspected: Arrays and GPtrArray, singly/doubly linked lists, queues, hash tables, balanced trees and sequence descriptions; representation, operation costs and ownership.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution. Generic sorting descriptions are not substituted for the specific Array.sort contract.

## Source D10

[GLib GArray operations](https://docs.gtk.org/glib/struct.Array.html)

Inspected: Contiguous data pointer relocation, growth, shallow copy, remove_index and remove_index_fast, binary_search and sorted-input caveat.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D11

[GLib GBytes subview construction](https://docs.gtk.org/glib/ctor.Bytes.new_from_bytes.html)

Inspected: offset/length bounds, parent reference retention, full-range reference and since-2.56 slice simplification; 2.90.0 page.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D12

[Linux kernel linked-list API](https://docs.kernel.org/core-api/list.html)

Inspected: Declaration/initialization with embedded list_head, container_of/list_entry, list_del poisoning versus object freeing, traversal and safe deletion examples.

Limits: Rolling kernel documentation inspected 2026-10-03; kernel-only API, not a selected kernel release or userspace portability claim.

## Source D13

[GLib GHashTable](https://docs.gtk.org/glib/struct.HashTable.html)

Inspected: Hash table API and ownership; add/replace, lookup NULL ambiguity, foreach mutation restriction and destroy callbacks.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D14

[GLib GTree](https://docs.gtk.org/glib/struct.Tree.html)

Inspected: Balanced-tree API, comparison ordering, sorted traversal, unique-key replacement and lower/upper-bound entries.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D15

[GLib GQueue](https://docs.gtk.org/glib/struct.Queue.html)

Inspected: Head/tail/length representation, push/pop at each end, returned payloads and unlink versus freeing.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D16

[GLib GAsyncQueue priority ordering](https://docs.gtk.org/glib/method.AsyncQueue.sort.html)

Inspected: Priority comparator worked example, head ordering and internally locked sort; viewed version 2.89.3.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution. Does not establish a heap or logarithmic insertion.

## Source D17

[GCC 15.2 enum-switch warning contract](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Warning-Options.html)

Inspected: -Wswitch and -Wswitch-enum, default-label distinction and enum flag exception.

Limits: Optional compiler diagnostics; selected section, not an exhaustive pattern analysis or executed compiler result.

## Source D18

[GCC 15.2 GNU C designated range initialization](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Designated-Inits.html)

Inspected: Inclusive range designator, one evaluation of initializer side effects, constant indices, GNU extension and GNU C++ exclusion.

Limits: Compiler extension; no test or cross-compiler support inference.

## Source D19

[GLib stable GArray sorting](https://docs.gtk.org/glib/type_func.Array.sort.html)

Inspected: Stable-since-2.32 guarantee and qsort-style comparator on generated 2.89.4 page.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution. No auxiliary allocation or rollback bound established.

## Source D20

[GLib memory-allocation policy](https://docs.gtk.org/glib/memory.html)

Inspected: g_malloc-family failure terminates applications; GLib containers use it; g_try alternatives and matching allocator/free requirements; 2.90.0 page.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D21

[GNU libc array sort contract and implementation strategy](https://sourceware.org/glibc/manual/latest/html_node/Array-Sort-Function.html)

Inspected: Manual 9.3: qsort total order including NaNs, position-independent comparator, non-stability, attempted merge-sort auxiliary allocation and fallback.

Limits: Rolling latest manual inspected 2026-10-03, not a pinned binary; no quantitative fallback bound or universal ISO allocation guarantee.

## Source D22

[GNU libc array search contract](https://sourceware.org/glibc/manual/latest/html_node/Array-Search-Function.html)

Inspected: Manual 9.2: lfind/lsearch contrast, bsearch key partition, arbitrary duplicate match, NULL and binary-search implementation; C23 qualifier-generic return.

Limits: Rolling latest manual inspected 2026-10-03; no numeric bsearch complexity bound specified in inspected text.

## Source D23

[GNU libc worked record-key sorting/search](https://sourceware.org/glibc/manual/latest/html_node/Search_002fSort-Example.html)

Inspected: Manual 9.4 critter records, comparator extracting name fields, qsort and bsearch call sites.

Limits: Documented user-written construction, not a once-per-element key-caching API or executed result here.

## Source D24

[GLib predicate/equality array search](https://docs.gtk.org/glib/type_func.PtrArray.find_with_equal_func.html)

Inspected: First matching element, callback versus pointer equality, TRUE/FALSE and index undefined when absent; 2.89.0 page.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D25

[GLib GTree lower boundary](https://docs.gtk.org/glib/method.Tree.lower_bound.html)

Inspected: First not-less node, NULL when no such node, since 2.68; 2.89.4 page.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D26

[GLib GTree upper boundary](https://docs.gtk.org/glib/method.Tree.upper_bound.html)

Inspected: First strictly greater node and NULL result, since 2.68.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D27

[GLib immutable bytes](https://docs.gtk.org/glib/struct.Bytes.html)

Inspected: Immutable byte storage, reference counting and subviews, distinct from arbitrary persistent sequence updates.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution. This candidate does not establish F04.persistent_sequence.

## Source D28

[GLib mutable sequence tree](https://docs.gtk.org/glib/struct.Sequence.html)

Inspected: Tree-backed mutable sequence, insertion/removal/set, iteration and sorting/search APIs.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution. Candidate review does not establish persistent updates, predicate partition or top-k selection.

## Source D29

[GLib GHashTable hash/equality construction](https://docs.gtk.org/glib/type_func.HashTable.new.html)

Inspected: Hash/equality callbacks, NULL defaults to direct hash/equality and key/value ownership.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D30

[GLib set insertion and duplicate survivor](https://docs.gtk.org/glib/type_func.HashTable.add.html)

Inspected: add equivalent to replace(key,key), existing key replacement/freeing, since 2.32; viewed 2.89.3.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D31

[GLib priority-sorted queue insertion](https://docs.gtk.org/glib/method.AsyncQueue.push_sorted.html)

Inspected: Requires previously sorted queue with same comparator and locks internally; viewed 2.89.4.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D32

[GLib asynchronous queue removal](https://docs.gtk.org/glib/method.AsyncQueue.pop.html)

Inspected: Head removal and blocking when empty; returned data ownership; viewed 2.89.0.

Limits: GLib external library; rolling generated API views inspected 2026-10-03 show 2.89.x or 2.90.0, not a pinned installed release. No execution.

## Source D33

[ICU UTF-8 safe iteration](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/utf8_8h.html)

Inspected: U8_NEXT and U8_NEXT_OR_FFFD: byte offsets, length precondition, illegal-sequence negative sentinel versus replacement.

Limits: Generated API labelled ICU 78.3; inspected stable macros, not draft macro additions.

## Source D34

[ICU boundary analysis](https://unicode-org.github.io/icu/userguide/boundaryanalysis/)

Inspected: Character/grapheme boundaries and UAX 29; C ubrk_open and C++ createCharacterInstance; locale tailoring.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Unicode/data identity separately from ICU 78 release.

## Source D35

[ICU 78 release and Unicode data versions](https://blog.unicode.org/2025/10/icu-78-released.html)

Inspected: ICU 78 release announcement: Unicode 17 and CLDR 48.

Limits: Release-family identity; rolling user guides/API pages inspected separately; not an installed ICU audit.

## Source D36

[ICU explicit normalization](https://unicode-org.github.io/icu/userguide/transforms/normalization/)

Inspected: Normalizer2 normalization/quick-check and NFC/NFD/NFKC/NFKD forms; C/C++ API availability since ICU 4.4.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D37

[ICU named-locale collation APIs](https://unicode-org.github.io/icu/userguide/collation/api.html)

Inspected: Collator::createInstance/ucol_open, locale/language-tag selection, strengths and locale fallback.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Named data version taken from ICU 78 release, not inferred from OS locale.

## Source D38

[ICU character-set converter policies](https://unicode-org.github.io/icu/userguide/conversion/converters.html)

Inspected: Named converter creation, stateful buffer/flush handling, UErrorCode and STOP/SUBSTITUTE/SKIP/ESCAPE callbacks; default substitution and default-ignorable exception.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D39

[libsodium binary/text helpers](https://libsodium.gitbook.io/doc/helpers)

Inspected: Hexadecimal encoding/decoding and base64 variants; size formulas, ORIGINAL/URLSAFE padding variants, ignore/end pointers and 0/-1 decoding results.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Helpers only; no cryptographic or constant-time qualification transferred to unrelated operations.

## Source D40

[GMP integer import/export layout](https://gmplib.org/manual/Integer-Import-and-Export)

Inspected: mpz_import/mpz_export word count/order/size/endian/nails; unsigned magnitude; caller-provided versus allocated output; zero-count behavior.

Limits: GNU MP 6.3.0; integer magnitude format, not a general structure serializer; buffer capacity remains caller responsibility.

## Source D41

[GMP allocation failure contract](https://gmplib.org/manual/Custom-Allocation)

Inspected: Custom allocation functions cannot return NULL; out-of-memory must terminate, longjmp/C++ exception recovery has undefined results.

Limits: GNU MP 6.3.0 manual; first URL fetch timed out, linked .html route resolved to readable same section.

## Source D42

[GMP arbitrary-precision integer interface](https://gmplib.org/manual/Integer-Functions)

Inspected: mpz_t integer functions, initialization/lifetime and arithmetic API groups.

Limits: GNU MP 6.3.0 manual; library mechanism, no installation or measured cost.

## Source D43

[GMP storage management](https://gmplib.org/manual/Memory-Management)

Inspected: mpz_t/mpq_t automatic storage growth, non-shrinking retained allocation and explicit clear/reallocation.

Limits: GNU MP 6.3.0 manual; resource policy read with Custom Allocation.

## Source D44

[GMP exact rational interface](https://gmplib.org/manual/Rational-Number-Functions)

Inspected: mpq_t canonical form and arithmetic; assignment versus arithmetic canonicalization responsibilities.

Limits: GNU MP 6.3.0 manual; callers must respect nonzero denominator/canonical form.

## Source D45

[Clang elementwise saturation builtins](https://releases.llvm.org/20.1.0/tools/clang/docs/LanguageExtensions.html)

Inspected: Elementwise builtins section: integer scalar/vector add_sat/sub_sat, representable endpoint clamping, excluded bool/enumeration types.

Limits: Clang 20.1.0 extensions; documentation calls this area work in progress. No ISO or machine-instruction portability promise.

## Source D46

[GCC vector extensions](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Vector-Extensions.html)

Inspected: vector_size lane layout, arithmetic/bitwise operations, no integer promotions, target synthesis, bounds and excessive vector shifts.

Limits: GCC 15.2 extension for C/C++; target may synthesize narrower modes, no guaranteed hardware SIMD or measured speed.

## Source D47

[GNU libc byte/string conventions](https://sourceware.org/glibc/manual/latest/html_node/String_002fArray-Conventions.html)

Inspected: Counted mem operations versus NUL-terminated str/wcs operations; byte versus wide-character counts.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Used for ISO C API convention, not GNU-only names.

## Source D48

[GLib explicit UTF-8 validation](https://docs.gtk.org/glib/func.utf8_validate.html)

Inspected: Byte-length/termination modes, FALSE and end pointer on invalid input; positive length also rejects embedded NUL.

Limits: Generated GLib 2.90.0 view, not installed release. Valid UTF-8 is a precondition of many APIs, not a char-array invariant.

## Source D49

[GNU libc bounded formatted output](https://sourceware.org/glibc/manual/latest/html_node/Formatted-Output-Functions.html)

Inspected: printf argument formatting; snprintf size including NUL, would-have-written count, truncation test and negative error.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D50

[GNU libc output conversion grammar](https://sourceware.org/glibc/manual/latest/html_node/Output-Conversion-Syntax.html)

Inspected: Flags, minimum width, precision, type modifiers and conversion arguments; positional argument notation identified as extension.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. ISO conversions only claimed; no embedded-source expression evaluator.

## Source D51

[PCRE2 matching algorithms](https://www.pcre.org/current/doc/html/pcre2matching.html)

Inspected: Depth-first backtracking pcre2_match versus breadth-first alternative pcre2_dfa_match; Perl/backreference feature distinction.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Current manual, not pinned PCRE2 release or a linear-time guarantee.

## Source D52

[PCRE2 match/resource limits](https://www.pcre.org/current/doc/html/pcre2api.html)

Inspected: Match-context heap/match limits, negative error returns, per-start-position counter restart and JIT's separate memory controls.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D53

[GLib UTF-8 substring](https://docs.gtk.org/glib/func.utf8_substring.html)

Inspected: Character-offset start/end requirements, end=-1, newly allocated owned result and g_free.

Limits: Generated GLib 2.90.0 view; valid UTF-8 and in-range boundaries are caller preconditions.

## Source D54

[GLib UTF-8 offset precondition](https://docs.gtk.org/glib/func.utf8_offset_to_pointer.html)

Inspected: Character-offset traversal; does not stop at string end, caller must ensure offset is within bounds.

Limits: Generated GLib 2.89.3 view; rolling API, not uniform checked indexing.

## Source D55

[GNU libc literal substring search](https://sourceware.org/glibc/manual/latest/html_node/Search-Functions.html)

Inspected: strstr returns first byte of literal substring, null if absent, haystack for empty needle; NUL-terminated input.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D56

[GLib delimiter splitting](https://docs.gtk.org/glib/func.strsplit.html)

Inspected: Delimiter removed, empty-field example, empty input special case, max_tokens remainder and allocated result disposal.

Limits: Generated GLib 2.90.0 view; normal GLib allocation policy remains fatal on exhaustion.

## Source D57

[GLib string-vector joining](https://docs.gtk.org/glib/func.strjoinv.html)

Inspected: Separator between fields, empty vector and single-element cases, owned allocated string.

Limits: Generated GLib 2.90.0 view; allocation policy read with existing D20.

## Source D58

[GNU libc integer parsing](https://sourceware.org/glibc/manual/latest/html_node/Parsing-of-Integers.html)

Inspected: strtol radix 0/2..36, prefix/end pointer/no-digits and ERANGE handling; locale-dependent extensions.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. C23 binary prefix is mode/version qualified; no atoi error guarantee inferred.

## Source D59

[GNU libc floating text output](https://sourceware.org/glibc/manual/latest/html_node/Floating_002dPoint-Conversions.html)

Inspected: Floating width/precision/conversions, %a exact-text purpose and precision/radix qualification, infinity/NaN text.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Does not imply default %g round-trips all values or preserve NaN payloads.

## Source D60

[libmpdec decimal context](https://www.bytereef.org/mpdecimal/doc/libmpdec/context.html)

Inspected: Precision/exponent range, rounding modes, status/traps, SIGFPE default trap handler, MPD_Malloc_error and correct-rounding limits.

Limits: mpdecimal 4.0.1 documentation; provider library, not universal native C/C++ decimal type.

## Source D61

[GNU libc complex values](https://sourceware.org/glibc/manual/latest/html_node/Complex-Numbers.html)

Inspected: C99 float/double/long double complex values, construction via complex.h and imaginary unit.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. C23 optional support qualification comes from N3096 7.3.1.

## Source D62

[GNU libc mathematics families](https://sourceware.org/glibc/manual/latest/html_node/Mathematics.html)

Inspected: math.h/complex.h families and float/double/long double variants; TS floating types and target restrictions.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D63

[GNU libc roots/powers/logarithms](https://sourceware.org/glibc/manual/latest/html_node/Exponents-and-Logarithms.html)

Inspected: Exponentiation/logarithm families and range/domain signaling.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D64

[GNU libc trigonometric functions](https://sourceware.org/glibc/manual/latest/html_node/Trig-Functions.html)

Inspected: sin/cos/tan float/double/long double families; radians and ranges.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D65

[GNU libc mathematical error policy](https://sourceware.org/glibc/manual/latest/html_node/Math-Error-Reporting.html)

Inspected: Domain, overflow/underflow, errno and floating exceptions, exceptional values and real versus complex square root.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. GNU libc behavior, not every conforming C/C++ library.

## Source D66

[GNU libc mathematical accuracy limits](https://sourceware.org/glibc/manual/latest/html_node/Errors-in-Math-Functions.html)

Inspected: Correct rounding exceptions versus few-ULP goals for other functions; known bugs and IBM long-double qualification.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Accuracy goals explicitly not universal proven error bounds.

## Source D67

[Clang 20.1.0 Blocks language specification](https://releases.llvm.org/20.1.0/tools/clang/docs/BlockLanguageSpec.html)

Inspected: Block type/literals, capture, __block, copy and release; lexical environment and storage lifetime.

Limits: Fixed Clang 20.1.0 compiler extension, not ISO C23. Runtime availability, Block_copy allocation-failure handling and target ABI were not qualified.

## Source D68

[GObject GClosure structure and invocation](https://docs.gtk.org/gobject/struct.Closure.html)

Inspected: Closure, marshalling, reference counting, invocation and explicit invalidation.

Limits: Rolling primary API view reports GObject 2.90.0; no installed version or ABI qualification.

## Source D69

[GObject g_cclosure_new](https://docs.gtk.org/gobject/type_func.CClosure.new.html)

Inspected: Callback, last user_data argument, destroy_data finalization notification and floating reference.

Limits: Rolling primary API view reports 2.89.3, distinct from Closure's 2.90.0 view; common documented mechanism only.

## Source D70

[c-iterators author's C99 construction](https://github.com/TotallyNotChase/c-iterators)

Inspected: README: Maybe/Iterable next and exhaustion; lazy Fibonacci/take/map example; map implementation and illustrative filter implementation; one traversal without intermediate element collections.

Limits: Unversioned master demonstration, not a qualified dependency release. Filter is explanatory construction rather than a fully packaged implementation; wrapper storage and callback effects remain caller obligations.

## Source D71

[Simon Tatham: Coroutines in C](https://www.chiark.greenend.org.uk/~sgtatham/coroutines.html)

Inspected: crBegin/crReturn/crFinish decompressor; ground rules, evaluation and refinements including explicit reentrant context.

Limits: Author's switch/state-machine construction, not native suspended stack semantics; historical unversioned article.

## Source D72

[libmill reference](https://libmill.org/documentation.html)

Inspected: Coroutine scheduling, blocking-call caveat, typed channels, chr/chs, chdone sentinel and chclose reference counts.

Limits: Unversioned manual with installation example 1.18; documented Unix/compiler/architecture scope only, no C23/Windows binary qualification or stack budget.

## Source D73

[GIO FileEnumerator close](https://docs.gtk.org/gio/method.FileEnumerator.close.html)

Inspected: Explicit close releases resources, automatic close on last reference, boolean/GError and cancellable contract.

Limits: Rolling GIO 2.90.0 view; early break does not itself drop an independently held reference.

## Source D74

[c-iterplus fold example and abstractions](https://github.com/TotallyNotChase/c-iterplus)

Inspected: README common-prefix fold with explicit allocated initial accumulator and caller-freed result; fold/reduce inventory and backing-state lifetimes.

Limits: Unversioned master. Generated fold header and raw-source routes failed; direction, empty-input and reassociation contract remain unqualified.

## Source D75

[P99 programming conventions: default-argument macros](https://gustedt.gitlabpages.inria.fr/p99/p99-html/conventions.html)

Inspected: Use of temporary lvalues: hostname/P99_CALL_DEFARG, omitted-position defarg macros, call-site compound literal and block lifetime.

Limits: Historical C99/C11 toolbox, rolling documentation. Only default-argument example relied upon; unrelated arithmetic prose is not evidence for C23 numeric semantics.

## Source D76

[P99 default-argument API](https://gustedt.gitlabpages.inria.fr/p99/p99-html/group__default__arguments.html)

Inspected: P99_CALL_DEFARG, P99_DECLARE_DEFARG and P99_DEFINE_DEFARG inventory.

Limits: Rolling historical toolbox documentation; default-position macros do not establish named-parameter or keyword-only semantics.

## Source D77

[libffi primary manual source](https://raw.githubusercontent.com/libffi/libffi/master/doc/libffi.texi)

Inspected: The Basics and Simple Example: ffi_prep_cif, type/ABI status, ffi_call argument address vector and result storage; variadic promotion constraints.

Limits: Rolling master manual source, not pinned release. HTML manual routes failed; raw upstream source succeeded. ABI/type metadata and storage lifetime are caller responsibilities.

## Source D78

[P99_DECLARE_DEFARG binding scope](https://gustedt.gitlabpages.inria.fr/p99/p99-html/group__default__arguments_ga118e9c06ec0818f31fd1ada56b30c7d1.html)

Inspected: Expressions must resolve in outer declaration scope; empty expression means no default.

Limits: Rolling historical documentation; separate from call-site default macro form.

## Source D79

[GObject type-system concepts](https://docs.gtk.org/gobject/concepts.html)

Inspected: Class/instance initialization, single-parent registration, explicit interfaces and checked receiver example; object properties and construction hooks.

Limits: Rolling GLib/GObject 2.90.0 documentation; provider conventions, not ISO C classes.

## Source D80

[GObject class tutorial](https://docs.gtk.org/gobject/tutorial.html)

Inspected: Private instance data, explicit-self methods, virtual/default methods, parent chaining and overriding interface methods.

Limits: Rolling 2.90.0; source visibility and typed callbacks are not a memory-safety boundary.

## Source D81

[GIO fallible object initialization](https://docs.gtk.org/gio/iface.Initable.html)

Inspected: GInitable initialization-before-use, g_initable_new NULL/GError/unref failure, invalid operations before successful init.

Limits: Rolling 2.90.0; API since 2.22; does not change GLib abort-on-OOM policy.

## Source D82

[Interface99 primary implementation guide](https://github.com/Hirrolot/interface99)

Inspected: Shape erased layout and generated static vtable; impl/implExtern; superinterfaces, default functions and explicit override naming.

Limits: Unpinned master C99 macro library. Multiple interface inheritance is not multiple stateful class inheritance; no runtime or release qualification.

## Source D83

[COS author paper](https://arxiv.org/pdf/1003.2547)

Inspected: Sections 2.2, 5.1 and 5.2: separately defined classes/generics/methods, pair specialization precedence, around-method caveat, unrecognized messages and forwarding to another receiver.

Limits: arXiv 1003.2547 first submitted 2010; retrieved PDF footer 2018/6/1. Historical provider study, not present compiler/performance qualification.

## Source D84

[Clang 20.1 C function overloading extension](https://releases.llvm.org/20.1.0/tools/clang/docs/AttributeReference.html#overloadable)

Inspected: C overloadable ranking differences and unstable mangling warning; static inline recommendation.

Limits: Fixed 20.1.0 documentation. Function overloading is not user-defined operator or index syntax.

## Source D85

[CBMC function contracts](https://diffblue.github.io/cbmc/contracts-functions.html)

Inspected: Requires/ensures, assigns/frees, old values; sum example and distinction between enforce-contract verification and replacing a call with its contract.

Limits: Rolling primary manual; no invocation or proof result. Claims concern explicitly encoded obligations under the configured verification model.

## Source D86

[GObject runtime instance test](https://docs.gtk.org/gobject/func.TYPE_CHECK_INSTANCE_TYPE.html)

Inspected: G_TYPE_CHECK_INSTANCE_TYPE boolean test and NULL-false behavior.

Limits: Rolling page reports 2.89.3; requires a real GTypeInstance, not arbitrary-address validation.

## Source D87

[GObject checked cast warning](https://docs.gtk.org/gobject/func.TYPE_CHECK_INSTANCE_CAST.html)

Inspected: Wrong-type warning followed by cast; NULL returns NULL.

Limits: Rolling 2.90.0; cast macro alone is not failure-rejecting conversion.

## Source D88

[GModule runtime loader](https://docs.gtk.org/gmodule/modules.html)

Inspected: Loading and symbol lookup example, error handling and close; dlopen/Windows DLL platforms and global-constructor deadlock warning.

Limits: Rolling GModule 2.90.0; loading does not establish a stable plugin ABI.

## Source D89

[LV2 Core versioning](https://lv2plug.in/ns/lv2core)

Inspected: Core 18.6; minorVersion/microVersion, stable URI compatibility, mandatory/optional ports and experimental-version exception.

Limits: Specific plugin protocol, not universal OS/compiler ABI, security isolation or arbitrary C/C++ object-layout stability.

## Source D90

[LV2 Core C binary interface](https://lv2plug.in/c/html/group__lv2core.html)

Inspected: LV2_Descriptor callbacks/handle, instantiate/cleanup, features and C-linkage lv2_descriptor or lv2_lib_descriptor entry.

Limits: Rolling generated core header documentation used with core 18.6 specification; same target C ABI still required.

## Source D91

[Linux livepatch consistency](https://docs.kernel.org/livepatch/livepatch.html)

Inspected: Per-task consistency, stack-safe transition/kernel-exit switching, old function frames, structure/lock changes and force/unload caveats.

Limits: Rolling kernel documentation; kernel livepatch only, not a portable C user-process mechanism.

## Source D92

[GObject final types](https://docs.gtk.org/gobject/flags.TypeFlags.html)

Inspected: G_TYPE_FLAG_FINAL creates a non-derivable leaf; described as since 2.70.

Limits: Rolling page reports 2.89.4; final leaf is not an enumerated extensible family.

## Source D93

[STC generated C type families](https://github.com/stclib/STC)

Inspected: README T/i_key/i_val configuration, comparison/clone/drop hooks, generic containers and header instantiation examples.

Limits: Rolling unpinned upstream README, inspected 2026-10-03; C99 provider, not a C23 language template facility; no build or performance qualification.

## Source D94

[P99 generic type expressions](https://gustedt.gitlabpages.inria.fr/p99/p99-html/group__generic.html)

Inspected: P99_GENERIC, P99_TYPED_TERN, P99_GENERIC_SIZE and P99_GENERIC_LIT finite type/value choices.

Limits: Unpinned author documentation describing C11 anticipation; comparative claims about C++ not adopted.

## Source D95

[Clang nullability and consumed annotations](https://releases.llvm.org/20.1.0/tools/clang/docs/AttributeReference.html)

Inspected: Nullability/_Nullable/_Nonnull; contrast with nonnull function attributes; experimental consumed-state class annotations as a non-C counterexample.

Limits: Clang 20.1.0 provider; annotations are not blanket runtime safety. Consumed classes do not establish C exactly-once typing.

## Source D96

[Clang C module-map semantics](https://releases.llvm.org/20.1.0/tools/clang/docs/Modules.html)

Inspected: Semantic import model; problems not solved (namespaces/versioning/binary distribution); includes-as-imports and -fmodules.

Limits: Clang 20.1.0 extension for C headers, not C++20 named-module semantics. Historical C++ import-proposal wording on page not used.

## Source D97

[Deputy dependent C checker technical report](https://bantha.org/~jcondit/deputy-tr-2006.pdf)

Inspected: 2006 report: mutable dependent bounds, flow-insensitive checking versus flow-sensitive optimization, union selectors, inserted checks, soundness sketch and trusted-code/thread assumptions.

Limits: Historical C extension, not current C23 support; runtime checks and trusted escapes retained. Alternate author-hosted PDF after Berkeley PDF route failed.

## Source D98

[Metalang99 preprocessing metafunctions](https://github.com/Hirrolot/metalang99)

Inspected: README lists/filter/partial-application and recursive factorial examples; preprocessing code-generation boundary.

Limits: Rolling master, inspected 2026-10-03; token metafunctions are not automatically C type constructors or polymorphic runtime values.

## Source D99

[Session C protocol checking](https://www.doc.ic.ac.uk/~wl/papers/12/heart12nn.pdf)

Inspected: 2012 author paper section 2.4: messaging API, Scribble endpoint protocols, send/receive/branch/loop conformance checking.

Limits: Historical research provider; no arbitrary C23 support, deployment, network-failure or liveness qualification.

## Source D100

[Frama-C WP proof boundary](https://www.frama-c.com/fc-plugins/wp.html)

Inspected: WP weakest-precondition generation from ACSL; Qed simplification and external Alt-Ergo/Coq/Z3/CVC4/Why3 routes.

Limits: Rolling plugin description; external verification does not establish proof terms as C program values.

## Source D101

[2LS termination analysis](https://github.com/diffblue/2ls)

Inspected: README language subset, template abstract domains, ranking functions, modular termination and universal/context-sensitive/precondition modes.

Limits: Rolling README; listed release 0.10 January 2023; C89/C99/most C11, not arbitrary C23. No analysis run.

## Source D102

[GNU preprocessor once-only headers](https://gcc.gnu.org/onlinedocs/cpp/Once-Only-Headers.html)

Inspected: Wrapper #ifndef, duplicate inclusion prevention and guard-name conventions.

Limits: Rolling GNU documentation; header guards are not recursive semantic-module initialization.

## Source D103

[Splint 3.1.1-1 ownership annotations](https://splint.org/manual/html/sec5.html)

Inspected: Section 5: only transfer/dead references, temp, owned/dependent, stack escape, release obligations.

Limits: Historical 2003 manual, annotation-dependent C checking; dependent-reference lifetimes remain programmer obligations. Not established C23 frontend support.

## Source D104

[GLib g_steal_pointer](https://docs.gtk.org/glib/func.steal_pointer.html)

Inspected: Clearing the supplied pointer and returning its prior value; ownership-transfer examples.

Limits: Rolling 2.90.0 view, available since 2.44; no invalidation of other aliases.

## Source D105

[GLib GRWLock](https://docs.gtk.org/glib/struct.RWLock.html)

Inspected: Reader/writer exclusion, unspecified reader-versus-writer priority and synchronized array example.

Limits: Rolling 2.90.0 documentation; cooperative runtime lock discipline, not borrow checking.

## Source D106

[APR 1.7 pools](https://apr.apache.org/docs/apr/1.7/group__apr__pools.html)

Inspected: Pool create/palloc, abort/status failure paths, clear versus destroy, subpools and registered cleanups.

Limits: Versioned 1.7 API documentation; explicit lifetime management and provider thread rules, not lexical escape checking.

## Source D107

[GCC 15.2 cleanup attribute](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Common-Variable-Attributes.html)

Inspected: cleanup: automatic locals, reverse declaration order, ignored result, -fexceptions unwinding, undefined behavior if the function does not return normally.

Limits: Compiler extension; not C23 destruction semantics or a universal nonlocal-exit guarantee.

## Source D108

[GLib automatic cleanup](https://docs.gtk.org/glib/auto-cleanup.html)

Inspected: g_auto/g_autoptr/g_autofree, required initialization, cleanup definitions and early-return example.

Limits: Rolling documentation; GCC/Clang extension dependency, not portable ISO C syntax.

## Source D109

[GIO asynchronous output-stream close](https://docs.gtk.org/gio/method.OutputStream.close_async.html)

Inspected: close_async callback, close_finish result, priority/cancellable and default asynchronous fallback.

Limits: Rolling 2.90.0 view; callback asynchronous protocol, not C coroutine suspension.

## Source D110

[GIO output-stream close failure contract](https://docs.gtk.org/gio/method.OutputStream.close.html)

Inspected: Flush/close sequencing, first error, idempotence, cancellation leaves stream closed but does not promise flushed data, backing-resource qualification.

Limits: Rolling 2.90.0 view; concrete GOutputStream operation, not arbitrary asynchronous cancellation cleanup.

## Source D111

[GLib atomic reference-counted box acquire](https://docs.gtk.org/glib/func.atomic_rc_box_acquire.html)

Inspected: Atomic increment of an existing rc-box reference.

Limits: Rolling 2.89.4 view; API since 2.58; explicit reference ownership and allocation-family obligations.

## Source D112

[GLib atomic reference-counted box release](https://docs.gtk.org/glib/func.atomic_rc_box_release_full.html)

Inspected: Atomic decrement; last-reference clear callback then free; callback-based weak references can race.

Limits: Rolling 2.89.3 view; API since 2.58; atomic count does not synchronize arbitrary contents.

## Source D113

[GObject weak references](https://docs.gtk.org/gobject/struct.WeakRef.html)

Inspected: Atomic promotion to strong reference, invalidation before dispose and behavior of pre-dispose weak references after resurrection.

Limits: Rolling 2.90.0 view; GObject protocol, not general raw-pointer weak references.

## Source D114

[BDWGC overview](https://www.hboehm.info/gc/)

Inspected: C malloc/C++ new replacement, supported ports and stable 8.2.8 versus development distribution.

Limits: Provider documentation; allocation integration is required, not an ISO C/C++ managed runtime.

## Source D115

[BDWGC algorithm description](https://www.hboehm.info/gc/gcdescr.html)

Inspected: Default stop-the-world conservative mark/sweep, root marking, transitive tracing and reclaiming unmarked storage.

Limits: Architecture documentation, not a latency or complete-reclamation guarantee.

## Source D116

[BDWGC interface overview](https://www.hboehm.info/gc/gcinterface.html)

Inspected: GC_MALLOC variants, incremental/forced collection, finalization caveats and C++ gc_allocator/root integration.

Limits: Rolling provider documentation; ordinary malloc/new containers are not automatically traced; port/compiler restrictions apply.

## Source D117

[BDWGC 8.2.8 public header](https://raw.githubusercontent.com/ivmai/bdwgc/v8.2.8/include/gc.h)

Inspected: GC_set_max_heap_size, incremental time-limit qualification, finalizer variants/order/self-cycles/resurrection, disappearing links, GC_invoke_finalizers and GC_reachable_here.

Limits: Fixed v8.2.8 source comments; no execution, root discovery or host configuration qualification.

## Source D118

[BDWGC finalization FAQ](https://www.hboehm.info/gc/faq.html)

Inspected: Finalization requires collection and may never run before process exit; library restrictions and resource-cleanup implications.

Limits: Rolling FAQ, not guaranteed prompt destruction.

## Source D119

[Boehm ISMM 2004 collector tutorial](https://hboehm.info/gc/04tutorial.pdf)

Inspected: PDF pages 6-8 and 14: non-moving conservative design, retention and delayed finalization; page 12 C++ integration.

Limits: Historical architecture statement, not a new release verification. Text inspected; screenshot fetch failed (502), and no visual-layout claim is made.

## Source D120

[GCC 15.2 extended asm](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Extended-Asm.html)

Inspected: Operands, target constraints, clobbers, asm goto and memory clobber versus CPU speculation barriers.

Limits: Compiler/target extension for C/C++; not portable assembly or a hardware fence guarantee.

## Source D121

[GCC 15.2 volatile accesses](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Volatiles.html)

Inspected: Observable volatile access rules, lack of ordering for non-volatile accesses, memory-barrier and bit-field cautions.

Limits: Provider interpretation of volatile; not atomicity or inter-thread synchronization.

## Source D122

[GCC 15.2 structure layout pragmas](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Structure-Layout-Pragmas.html)

Inspected: pack maximum member alignment, push/pop, supported values, target-dependent layout and interaction with packed attributes.

Limits: Compiler/ABI extension; no cross-toolchain binary-stability promise.

## Source D123

[Clang 20.1 AddressSanitizer](https://releases.llvm.org/20.1.0/tools/clang/docs/AddressSanitizer.html)

Inspected: Instrumented out-of-bounds/use-after-free/use-after-return/scope checks, enabling conditions, first-error exit and security considerations.

Limits: Diagnostic runtime and build coverage, not complete static memory safety or a production security boundary.

## Source D124

[Subversion C error propagation conventions](https://subversion.apache.org/docs/community-guide/conventions.html)

Inspected: Error-handling conventions: svn_error_t* result, SVN_ERR, output parameters on failure, child wrapping and svn_error_clear ownership.

Limits: Rolling Apache developer guide; not a C23 checked-exception system.

## Source D125

[Subversion svn_error_t structure](https://subversion.apache.org/docs/api/latest/structsvn__error__t.html)

Inspected: apr_err, message, child, pool and conditional debug location fields.

Limits: Rolling latest API; causal ownership is a library protocol.

## Source D126

[libhandler effect-handler API](https://raw.githubusercontent.com/koka-lang/libhandler/master/inc/libhandler.h)

Inspected: lh_handle/yield, operation modes, lh_resume lifetimes, scoped/tail/general resumptions, local-state acquire/release and fatal error codes.

Limits: Unpinned upstream master header; stack-copying provider assumptions and C++ support limits apply.

## Source D127

[libhandler provider scope](https://github.com/koka-lang/libhandler)

Inspected: C99 portability approach, stack/setjmp dependencies, current API instability and under-development C++ support/destructor unwinding configuration.

Limits: Rolling research library, not a C23 or C++23 feature or release qualification.

## Source D128

[GLib GVariant maybe extraction](https://docs.gtk.org/glib/method.Variant.get_maybe.html)

Inspected: Maybe-typed GVariant extraction: Nothing returns NULL; returned child is owned by caller.

Limits: Rolling view labels 2.89.3; API since 2.24; dynamic variant typing, not generic static Option<T>.

## Source D129

[FreeBSD 14.3 cap_rights_limit](https://man.freebsd.org/cgi/man.cgi?query=cap_rights_limit&sektion=2&manpath=FreeBSD+14.3-RELEASE)

Inspected: Descriptor rights reduction, CAP_READ example with separate cap_enter, EBADF/EINVAL/ENOSYS/ENOTCAPABLE.

Limits: FreeBSD 14.3-RELEASE platform libc/kernel contract, not portable ISO C/C++.

## Source D130

[CBMC manual](https://diffblue.github.io/cbmc/man/cbmc.html)

Inspected: Bounded assertion checking, unwinding assertions, memory model/architecture options, C23 option and C++98/03/11 frontend modes.

Limits: Rolling manual, not arbitrary C++23 support; no tool execution.

## Source D131

[VeriFast provider overview](https://github.com/verifast/verifast)

Inspected: Separation-logic annotated C concurrency, pure/lemma functions and listed thread-safety/confidentiality case studies.

Limits: Rolling research prototype; explicit soundness caveats require a separate source.

## Source D132

[VeriFast known soundness limitations](https://raw.githubusercontent.com/verifast/verifast/master/soundness.md)

Inspected: C target/macros assumptions, mutex_ghost_use unsoundness, aliasing/compiler flags, forward-progress and char-model caveats.

Limits: Unpinned master; successful checking alone is not a blanket race-free C23 subset certificate.

## Source D133

[ct-verif original research](https://www.usenix.org/conference/usenixsecurity16/technical-sessions/presentation/almeida)

Inspected: 2016 abstract: optimized LLVM constant-time checks, public-output-sensitive leakage and product-program reduction; Coq proof is for a core language.

Limits: Historical prototype and cited library case studies, not arbitrary modern C/C++ information-flow enforcement.

## Source D134

[GCC 15.2 pure/const attributes](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Common-Function-Attributes.html)

Inspected: pure/const optimization contracts and GNU counterparts of C23 unsequenced/reproducible; permitted memory reads/output parameters.

Limits: Compiler declarations are not evidence that all function bodies are purity-verified.

## Source D135

[GIO GTask](https://docs.gtk.org/gio/class.Task.html)

Inspected: Async-result/task data, captured thread-default main context, chaining and return_on_cancel background work/lock example.

Limits: Rolling page labels GLib 2.90.0; callbacks, not ISO C await; cancellation need not stop computation.

## Source D136

[libdill go](https://sustrik.github.io/libdill/go.html)

Inspected: Coroutine launch, 1MB guarded stack, coroutine declaration/argument restrictions, discarded result and allocation errors.

Limits: Author GitHub Pages documentation, unversioned; not all compiler/optimization combinations qualified.

## Source D137

[libdill coroutine bundles](https://sustrik.github.io/libdill/bundle.html)

Inspected: Bundle ownership, hclose cancellation through ECANCELED and wait until all contained coroutines exit.

Limits: Author-hosted unversioned documentation; explicit handle lifetime, not static lexical enforcement.

## Source D138

[libdill bundle_wait](https://sustrik.github.io/libdill/bundle_wait.html)

Inspected: Absolute millisecond deadlines, ETIMEDOUT and separate hclose to cancel remaining work.

Limits: Unversioned author-hosted API; a timed wait does not itself cancel the bundle.

## Source D139

[libdill C tutorial](https://sustrik.github.io/libdill/tutorial-basics.html)

Inspected: TCP coroutine server, shared deadline/cleanup and channel-fed statistics coroutine with private counters.

Limits: Unversioned worked C construction; message organization does not enforce raw-memory isolation.

## Source D140

[libdill chsend historical API snapshot](https://libdill.org/chsend.html)

Inspected: Indexed API snapshot: synchronous sender waits for receiver/deadline; byte-size mismatch, ECANCELED, EPIPE and ETIMEDOUT.

Limits: Search-indexed historical primary page; current top-level domain redirects away from project. Author GitHub Pages tutorial independently confirms channel API; no current release claim.

## Source D141

[OpenMP 5.2 worksharing-loop constructs](https://www.openmp.org/spec-html/5.2/openmpse66.html)

Inspected: Section 11.5 team binding, chunk scheduling, implicit barrier and reproducible schedule restrictions.

Limits: OpenMP compiler/runtime extension, not ISO C23 library or guaranteed speedup.

## Source D142

[GNU libitm language constructs](https://gcc.gnu.org/onlinedocs/libitm/C_002fC_002b_002b-Language-Constructs-for-TM.html)

Inspected: __transaction_atomic in C/C++, atomic isolation and C11/C++11 data-race-free preconditions.

Limits: Rolling GCC extension implementing draft transactional specification v1.1; outside C23/C++23.

## Source D143

[GNU libitm internals](https://gcc.gnu.org/onlinedocs/libitm/Internals.html)

Inspected: Rollback/commit methods, flat/closed nesting, conflict restart, irrevocable serial mode and unenforced starvation freedom.

Limits: Provider implementation contract; no rollback of arbitrary external side effects or durable transactions.

## Source D144

[librdkafka delivery and idempotence](https://raw.githubusercontent.com/confluentinc/librdkafka/master/INTRODUCTION.md)

Inspected: Delivery callbacks/retries and in-flight timeout possibly-persisted status; per-partition sequence IDs, idempotence configuration failures, consumer exclusion and transaction boundaries.

Limits: Rolling C/C++ client documentation; broker/client configuration matters, no application-wide exactly-once promise.

## Source D145

[rr record/replay scope](https://rr-project.org/)

Inspected: Deterministic process-group replay and CPU/OS, single-core and outside-shared-memory limitations.

Limits: Rolling Linux debugger tooling; no replay under arbitrary edited application versions.

## Source D146

[rr trace portability](https://github.com/rr-debugger/rr/wiki/Trace-portability)

Inspected: rr pack includes required executable files; target instruction/CPU support remains required.

Limits: Wiki edited 2018; preserves recorded binaries, not source-version migration.

## Source D147

[SQLite FTS5 reconciliation](https://www.sqlite.org/fts5.html)

Inspected: Sections 6.7 integrity-check rank=1 compares external content, SQLITE_CORRUPT_VTAB; 6.12 rebuild from content and no contentless rebuild.

Limits: Rolling SQLite 3 documentation; specific derived-index repair, not general self-stabilization.

## Source D148

[SQLite persistent schema transformation](https://www.sqlite.org/lang_altertable.html)

Inspected: Section 8 documented 12-step transactional table rebuild/INSERT SELECT, foreign-key validation and 3.25/3.26 rename compatibility.

Limits: Rolling SQLite 3 guide; persistent SQL data migration, not live C/C++ stack/object migration.

## Source D149

[systemd v258 service recovery policy](https://raw.githubusercontent.com/systemd/systemd/v258/man/systemd.service.xml)

Inspected: Restart/RestartSec, explicit stop exceptions, rate-limit references, TimeoutStopSec and forced shutdown; direct mode skips OnFailure.

Limits: Fixed v258 Linux process supervisor, not a portable language runtime or durable workflow engine.

## Source D150

[systemd v258 unit relationships](https://raw.githubusercontent.com/systemd/systemd/v258/man/systemd.unit.xml)

Inspected: PartOf one-way stop/restart, Upholds continuous restart with rate limits, OnFailure handler example, StartLimitIntervalSec/Burst/Action.

Limits: Fixed v258 configuration; restart relationships do not establish fault-state convergence.

## Source D151

[AWS durable workflow boundary](https://docs.aws.amazon.com/step-functions/latest/dg/choosing-workflow-type.html)

Inspected: Standard workflow persisted state/history versus Express execution and retry/idempotency distinctions.

Limits: Rolling service documentation; inspected C/C++ SDK routes did not establish a bound integration, so not promoted to language capability.

## Source D152

[Clang 20.1 ThreadSanitizer](https://releases.llvm.org/20.1.0/tools/clang/docs/ThreadSanitizer.html)

Inspected: Runtime instrumentation, report suppression/coverage gaps and explicit bug-detector security limits.

Limits: Execution-dependent diagnostics, not static race exclusion.

## Source D153

[Nix builder and store trust configuration](https://nix.dev/manual/nix/2.28/command-ref/conf-file)

Inspected: sandbox, sandbox-fallback, sandbox-paths, timeout, require-sigs and trusted-public-keys.

Limits: 2.28.8 manual; Linux namespaces; fixed-output network exception and administrator trust apply.

## Source D154

[Clang compiler plugins](https://releases.llvm.org/20.1.0/tools/clang/docs/ClangPlugins.html)

Inspected: FrontendAction/AST traversal during compilation; dynamically loaded plugins, pragma and attribute handlers.

Limits: Fixed Clang 20.1.0; native compiler extension, not ISO macro semantics or sandbox.

## Source D155

[Clang implementation limits](https://releases.llvm.org/20.1.0/tools/clang/docs/UsersManual.html)

Inspected: Controlling implementation limits: bracket depth, constexpr depth/steps and template recursion.

Limits: Fixed 20.1.0; diagnostics/backtrace limits must not be mistaken for work or memory quotas.

## Source D156

[GNU statement-expression macro capture counterexample](https://gcc.gnu.org/onlinedocs/gcc/Statement-Exprs.html)

Inspected: maxint local-name shadowing example and single-evaluation versus hygiene distinction.

Limits: Rolling GCC manual; GNU extension, not a current hygienic macro system.

## Source D157

[ZL hygienic macro research](https://www.schemeworkshop.org/2011/papers/Atkinson2011.pdf)

Inspected: Introduction and section 7 implementation scope: C/C++-compatible research language with an extended C-like core.

Limits: 2011 Atkinson/Flatt paper; no inspected C23/C++23-compatible release. Historical alternative only.

## Source D158

[libgccjit typed code construction](https://gcc.gnu.org/onlinedocs/jit/intro/tutorial02.html)

Inspected: Concrete square-function construction with typed parameters, expressions, blocks, compilation and invocation.

Limits: Rolling manual identifies 17.0.0 experimental; C API usable by C/C++, not source quotation or memory-safety proof.

## Source D159

[libgccjit compilation and ownership](https://gcc.gnu.org/onlinedocs/jit/topics/compilation.html)

Inspected: Context compilation, failed-context errors, result ownership and machine-code access.

Limits: 17.0.0 experimental documentation; client must respect result lifetime and function-pointer ABI.

## Source D160

[clangd editor features](https://clangd.llvm.org/features)

Inspected: Diagnostics, contextual completion, signature help, references, hover and rename limitations.

Limits: Rolling docs; correct compile configuration and editor integration matter; no typed-hole runtime.

## Source D161

[Clang RecoveryExpr boundaries](https://clang.llvm.org/doxygen/classclang_1_1RecoveryExpr.html)

Inspected: Detailed Description: malformed-expression subtrees, known return-type preservation, no C++ semantic meaning.

Limits: Rolling implementation reference; not an inspected source-level typed-hole protocol.

## Source D162

[Conan lockfile tutorial](https://docs.conan.io/2/tutorial/versioning/lockfiles.html)

Inspected: Recipe-version/revision snapshot, conditional architecture dependencies, strict versus partial locks.

Limits: 2.33.0 view; sample packages intentionally build nothing; no bit-identical binary guarantee.

## Source D163

[Conan dependency installation](https://docs.conan.io/2/reference/commands/install.html)

Inspected: install dependency graph, build/host profiles, --no-remote and strict lockfile options.

Limits: Rolling Conan 2 documentation identifies 2.33.0; not ISO tooling or a network sandbox.

## Source D164

[Reproducible Builds definition](https://reproducible-builds.org/docs/definition/)

Inspected: Identical source, build environment and instructions; environment/tool versions and bit-identical output criterion.

Limits: Rolling project guidance; requirements, not a C/C++ output guarantee.

## Source D165

[Reproducible Builds timestamps](https://reproducible-builds.org/docs/timestamps/)

Inspected: Timestamp nondeterminism and SOURCE_DATE_EPOCH strategy.

Limits: Rolling guidance; only cooperating tools honor the variable.

## Source D166

[Reproducible Builds archive metadata](https://reproducible-builds.org/docs/archives/)

Inspected: Archive order, timestamps, owner/group and permission metadata.

Limits: Rolling project guidance; must qualify the actual archiver and flags.

## Source D167

[Conan advisory audit](https://docs.conan.io/2/reference/commands/audit.html)

Inspected: scan transitive dependencies, list direct references, providers, contexts and severity threshold.

Limits: 2.33.0; experimental since 2.14; known advisories and provider coverage only.

## Source D168

[CMake related build directories](https://cmake.org/cmake/help/latest/command/add_subdirectory.html)

Inspected: Immediate processing of child CMakeLists and separate source/binary directories.

Limits: Rolling CMake page reports 4.4.4; build organization, not dependency resolution.

## Source D169

[GDB optimized-code debugging](https://www.sourceware.org/gdb/current/onlinedocs/gdb.html/Optimized-Code.html)

Inspected: Debug information and optimized-out variables, reordered execution, inline/tail-call boundaries.

Limits: Rolling GDB manual; target support and debug information required.

## Source D170

[GDB execution control](https://www.sourceware.org/gdb/current/onlinedocs/gdb.html/Stopping.html)

Inspected: Breakpoints, watchpoints, catchpoints and stop/resume workflow.

Limits: Rolling GDB manual; debugger is external authority, not ISO execution semantics.

## Source D171

[clang-format](https://releases.llvm.org/20.1.0/tools/clang/docs/ClangFormat.html)

Inspected: C/C++ formatter invocation, .clang-format style configuration and output/check modes.

Limits: Fixed 20.1.0; configurable formatting, not one ISO canonical style.

## Source D172

[LLVM libFuzzer](https://releases.llvm.org/20.1.0/docs/LibFuzzer.html)

Inspected: Coverage-guided input mutation, C callback harness, sanitizer integration and deterministic/resettable target requirements.

Limits: Fixed 20.1.0 documentation; execution feedback is not exhaustive verification; no run.

## Source D173

[ccache compilation reuse](https://ccache.dev/manual/4.11.3.html)

Inspected: Common hashes, direct/preprocessor/depend modes, source/include invalidation and sloppiness caveats.

Limits: Fixed 4.11.3 manual; unsafe relaxations and unsupported inputs can defeat correctness; no timing claim.

## Source D174

[clangd language-server entry](https://clangd.llvm.org/)

Inspected: Language Server Protocol and C/C++ editor integration.

Limits: Rolling primary page; no installed client/version qualification.

## Source D175

[Valgrind Massif resource profiling](https://valgrind.org/docs/manual/ms-manual.html)

Inspected: Heap snapshots/allocation trees, malloc/new interception, optional stacks and modeled allocator overhead.

Limits: Rolling manual; instrumented profile is not native wall-clock performance or exact allocator internals.

## Source D176

[GCC structured diagnostic output](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Diagnostic-Message-Formatting-Options.html)

Inspected: SARIF 2.1.0 sinks; legacy JSON deprecation; experimental output keys.

Limits: Fixed GCC 15.2.0; no inspected promise of unchanged diagnostic identifiers across compiler versions.

## Source D177

[OASIS SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html)

Inspected: Sections 3.14.27 columnKind, 3.27.5 ruleId, 3.30.5-8 line/column boundaries.

Limits: Stable interchange schema, not proof that every GCC error has a stable unique rule ID.

## Source D178

[CMake test registration](https://cmake.org/cmake/help/latest/command/add_test.html)

Inspected: enable_testing, named executable commands, target substitution, failure and cross-compilation rules.

Limits: Rolling CMake 4.4.4 view; explicit registration, not universal source-annotation discovery.

## Source D179

[CTest discovery and execution](https://cmake.org/cmake/help/latest/manual/ctest.1.html)

Inspected: Test selection/execution, --show-only=json-v1 discovery and JUnit results.

Limits: Rolling 4.4.4; execution not performed in this research.

## Source D180

[protobuf-c generated implementations and descriptors](https://protobuf-c.github.io/protobuf-c/gencode.html)

Inspected: Message/enum structures and descriptors; generated init, pack, unpack and free functions; caller buffer/allocator duties.

Limits: Documentation identifies 1.3.3; historical documented provider, no current-release compatibility claim.

## Source D181

[TinyCC runtime compilation](https://bellard.org/tcc/tcc-doc.html)

Inspected: Section 7 libtcc string compilation/global symbols; overview language extensions and script execution.

Limits: Unversioned upstream reference; no C23 completeness or sandbox guarantee.

## Source D182

[GObject runtime-named property access](https://docs.gtk.org/gobject/method.Object.get_property.html)

Inspected: String property name, GValue type adaptation and caller g_value_unset duty.

Limits: Rolling 2.90.0 view; registered properties only.

## Source D183

[GObject property enumeration](https://docs.gtk.org/gobject/class_method.Object.list_properties.html)

Inspected: GParamSpec array for registered class properties and caller-owned container.

Limits: Rolling GObject 2.90.0 view; not reflection of arbitrary C structures.

## Source D184

[glibc programmatic backtraces](https://sourceware.org/glibc/manual/latest/html_node/Backtraces.html)

Inspected: execinfo current-thread addresses, buffer bound, inlining/tail-call/frame-pointer limitations and safety table.

Limits: Rolling GNU libc manual; platform extension, async-signal/cancellation safety not guaranteed.

## Source D185

[theft C property testing](https://github.com/silentbicycle/theft)

Inspected: README generated inputs, shrinking/auto-shrinking and optional fork/timeout isolation.

Limits: Rolling upstream README, no pinned release or installed dependency.

## Source D186

[PicoC interactive workflow](https://github.com/jpoirier/picoc)

Inspected: README interactive -i example, variable/function deletion extension and platform library exposure.

Limits: Rolling repository README with historical v2.1 examples; no C23 conformance claim.

## Source D187

[libuv filesystem](https://docs.libuv.org/en/v1.x/fs.html)

Inspected: uv_fs sync/async modes, open/read/write/mkdir, request result and cleanup; Windows mode caveat.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D188

[libuv subprocesses](https://docs.libuv.org/en/v1.x/process.html)

Inspected: uv_process_options_t, stdio mapping, spawn failures, close/exit, signals and best-effort descriptor inheritance.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D189

[libuv handle closing](https://docs.libuv.org/en/v1.x/handle.html)

Inspected: uv_close asynchronous callbacks, descriptor closure and pending-request cancellation.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D190

[libuv TCP](https://docs.libuv.org/en/v1.x/tcp.html)

Inspected: bind/connect/listen via stream, sockaddr, keepalive versus deadline and close_reset.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D191

[libuv UDP](https://docs.libuv.org/en/v1.x/udp.html)

Inspected: UV_UDP_PARTIAL, recv callback zero/empty datagram distinction, sender address lifetime and send queues.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D192

[libcurl API overview](https://curl.se/libcurl/c/libcurl.html)

Inspected: C API easy/multi/share/URL scope, linking/build dependencies and handle use.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D193

[libcurl multi transfers](https://curl.se/libcurl/c/libcurl-multi.html)

Inspected: Application-driven concurrent transfers, completion messages, remove/easy cleanup/multi cleanup, blocking resolver exception.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D194

[GNU libmicrohttpd server reference](https://www.gnu.org/software/libmicrohttpd/manual/libmicrohttpd.html)

Inspected: Indexed primary sections: MHD_start_daemon/default URI callback, response status, CONNECTION_MEMORY_LIMIT/CONNECTION_LIMIT/TIMEOUT and NOTIFY_COMPLETED.

Limits: Historical reference-manual view (0.9.71 header); only indexed primary section extracts accessible. Full HTML, split HTML and PDF fetches timed out. No current production/security release qualification.

## Source D195

[cJSON parsing and ownership](https://github.com/DaveGamble/cJSON)

Inspected: ParseWithLengthOpts/trailing-data option, numeric double scope, nesting limit, print/preallocated output, Delete/free.

Limits: Primary rolling provider documentation inspected 2026-10-03; selected sections only, no pinned or installed binary qualification.

## Source D196

[SQLite C/C++ binding](https://www.sqlite.org/cintro.html)

Inspected: Connection/prepared-statement workflow open/prepare/bind/step/column/finalize/close; introduction scope.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D197

[ODBC interface/driver boundary](https://learn.microsoft.com/en-us/sql/odbc/reference/what-is-odbc?view=sql-server-ver17)

Inspected: ODBC 3.x API, Driver Manager and DBMS-specific implementations; interface does not add engine capabilities.

Limits: Official ODBC documentation, SQL Server v17 documentation view, not a specific installed driver.

## Source D198

[libuv clocks](https://docs.libuv.org/en/v1.x/misc.html)

Inspected: uv_hrtime arbitrary epoch/nanosecond units and uv_clock_gettime since 1.45 real-time versus monotonic.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D199

[GLib named time zones](https://docs.gtk.org/glib/ctor.TimeZone.new_identifier.html)

Inspected: Identifiers, Unix zoneinfo/TZ versus Windows sources, invalid identifier and ownership.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D200

[OpenSSL cryptographic random bytes](https://docs.openssl.org/3.5/man3/RAND_bytes/)

Inspected: RAND_bytes/ex/private provider selection, OS entropy/error state, return 1/-1/0.

Limits: OpenSSL 3.5 documentation; entropy/provider configuration must be qualified.

## Source D201

[OpenSSL libcrypto providers](https://docs.openssl.org/3.5/man7/ossl-guide-libcrypto-introduction/)

Inspected: EVP algorithm fetching, loaded contexts/properties, encryption/digest/MAC/KDF distinction.

Limits: OpenSSL 3.5 guide; API availability is not FIPS validation of a deployment.

## Source D202

[OpenSSL maintenance policy](https://openssl-library.org/policies/releasestrat/index.html)

Inspected: 3.5 LTS support through 2030-04-08; version policy.

Limits: Policy last modified 2026-05-07; no particular module/certificate/security assessment.

## Source D203

[GLib external key files](https://docs.gtk.org/glib/struct.KeyFile.html)

Inspected: INI-like groups/keys, load/save and typed getters.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D204

[GLib checked configuration conversion](https://docs.gtk.org/glib/method.KeyFile.get_integer.html)

Inspected: Missing key, invalid/out-of-range integer errors; zero result requires inspecting GError.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D205

[GLib structured logging](https://docs.gtk.org/glib/func.log_structured.html)

Inspected: Key-value fields and writer callback; fatal ERROR abort; unhandled writer has no implicit fallback.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D206

[Protobuf binary schema evolution](https://protobuf.dev/programming-guides/proto3/)

Inspected: Updating Message Type: field-number preservation, added fields, conditional numeric compatibility, JSON/text differences.

Limits: Proto3 binary-wire rules; not blanket source/ABI/runtime-version compatibility.

## Source D207

[GLib path joining](https://docs.gtk.org/glib/func.build_filename.html)

Inspected: Platform separators, relative result and allocated ownership.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D208

[GLib lexical canonical paths](https://docs.gtk.org/glib/func.canonicalize_filename.html)

Inspected: Absolute result, dot components, no symlink following or filesystem I/O.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D209

[Linux/POSIX directory traversal](https://man7.org/linux/man-pages/man3/nftw.3.html)

Inspected: nftw preorder/postorder, open-descriptor bound, FTW_DNR/NS, PHYS/MOUNT and repeated-file/cycle rules.

Limits: Linux man-pages 6.19 provider documentation; not ISO C or every target.

## Source D210

[Linux secure temporary creation](https://man7.org/linux/man-pages/man3/mkstemp.3.html)

Inspected: XXXXXX mutable template, O_EXCL, 0600, returned descriptor and EEXIST/error cases.

Limits: Linux man-pages 6.19; platform API, not all ISO temporary-file permission guarantees.

## Source D211

[Linux rename atomicity](https://man7.org/linux/man-pages/man2/rename.2.html)

Inspected: Atomic existing-destination replacement, symlinks, error preservation and EXDEV across mounts.

Limits: Linux man-pages 6.19; POSIX-flavored platform contract, not C rename universally.

## Source D212

[Linux durability boundary](https://man7.org/linux/man-pages/man2/fsync.2.html)

Inspected: File data/metadata synchronization, separate directory fsync and reported I/O errors.

Limits: Linux man-pages 6.19; filesystem/device qualification remains.

## Source D213

[Linux inotify limitations](https://man7.org/linux/man-pages/man7/inotify.7.html)

Inspected: Event masks, coalescing, IN_Q_OVERFLOW, nonrecursive watches, lost events and rebuilding cached state.

Limits: Linux man-pages 6.19; Linux API only, not portable file-watcher semantics.

## Source D214

[GNU argp entry point](https://sourceware.org/glibc/manual/latest/html_node/Argp.html)

Inspected: argp_parse, composed parsers, help/version, error returns and default exit behavior.

Limits: Primary rolling provider documentation inspected 2026-10-03; selected sections only, no pinned or installed binary qualification.

## Source D215

[GNU argp positional callbacks](https://sourceware.org/glibc/manual/latest/html_node/Argp-Parser-Functions.html)

Inspected: Option keys, ARGP_KEY_ARG, parser return/error protocol; not a worked subcommand router.

Limits: Primary rolling provider documentation inspected 2026-10-03; selected sections only, no pinned or installed binary qualification.

## Source D216

[libuv streams](https://docs.libuv.org/en/v1.x/stream.html)

Inspected: read callbacks, EOF/zero, buffer ownership, queued writes/try_write, shutdown and write_queue_size.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D217

[libuv system name resolution](https://docs.libuv.org/en/v1.x/dns.html)

Inspected: getaddrinfo hints/results, callback/synchronous modes, error and freeaddrinfo.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D218

[libuv cancellation](https://docs.libuv.org/en/v1.x/request.html)

Inspected: uv_cancel supported request types, executing-request failure, callbacks and retained memory.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D219

[libcurl URL components](https://curl.se/libcurl/c/libcurl-url.html)

Inspected: CURLU ownership, parse/set/get, relative URLs, opt-in encoding/decoding and appended queries.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D220

[libcurl redirects](https://curl.se/libcurl/c/CURLOPT_FOLLOWLOCATION.html)

Inspected: Default disabled; modes added 8.13, POST 301/302/303 behavior, protocol limits and credential/custom-header boundaries.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D221

[curl certificate verification](https://curl.se/docs/sslcerts.html)

Inspected: Default certificate/hostname checks; Schannel/native roots, Apple SecTrust and file-store/backend qualifications.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D222

[libcurl TLS version policy](https://curl.se/libcurl/c/CURLOPT_SSLVERSION.html)

Inspected: Minimum/maximum options, TLS 1.2 default minimum since 8.16 and backend/version qualifications.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D223

[libcurl response status](https://curl.se/libcurl/c/CURLINFO_RESPONSE_CODE.html)

Inspected: Last response code, zero before a response, separate proxy CONNECT status.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D224

[libcurl response headers](https://curl.se/libcurl/c/CURLOPT_HEADERFUNCTION.html)

Inspected: Whole non-NUL lines, all intermediate responses, short-return abort and response-boundary parsing.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D225

[libcurl body callback](https://curl.se/libcurl/c/CURLOPT_WRITEFUNCTION.html)

Inspected: Non-NUL chunks, callback byte count, short-return error/abort, pause and default fwrite.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D226

[libcurl upload streaming](https://curl.se/libcurl/c/CURLOPT_READFUNCTION.html)

Inspected: Caller buffer/count, EOF, premature EOF, abort/pause, default fread and redirect rewind.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D227

[libcurl pause/backpressure](https://curl.se/libcurl/c/curl_easy_pause.html)

Inspected: Read/write pause, cached-data replay, same-thread use and paused low-speed exemption; default-window 10 MB multiplexing example versus larger windows and uncompressed-chunk caching.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D228

[libcurl active-transfer removal](https://curl.se/libcurl/c/curl_multi_remove_handle.html)

Inspected: Halts this transfer outside callbacks; incomplete transfer can force connection closure, other transfers unaffected.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D229

[libcurl idle reuse age](https://curl.se/libcurl/c/CURLOPT_MAXAGE_CONN.html)

Inspected: Connection reuse rejection after idle age; default 118 seconds, not active eviction timer.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D230

[libcurl connection reuse](https://everything.curl.dev/transfers/conn/reuse.html)

Inspected: Easy versus multi pool ownership, completion/reuse, hostname-first lookup, idle limits and reasons reuse is rejected.

Limits: Rolling libcurl maintainer book, inspected 2026-10-03; protocol/backend/build remain deployment-specific.

## Source D231

[libcurl connect timeout](https://curl.se/libcurl/c/CURLOPT_CONNECTTIMEOUT.html)

Inspected: DNS and handshake phase, default 300 seconds, total timeout interaction.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D232

[libcurl total timeout](https://curl.se/libcurl/c/CURLOPT_TIMEOUT.html)

Inspected: Total transfer including connect/queue, default zero, low-speed alternatives and resolver signal caveat.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D233

[libcurl cookie input](https://curl.se/libcurl/c/CURLOPT_COOKIEFILE.html)

Inspected: Cookie engine activation, empty jar, import formats, domain omission and missing-file behavior.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D234

[libcurl cookie persistence](https://curl.se/libcurl/c/CURLOPT_COOKIEJAR.html)

Inspected: Cleanup-time file writing, inability to report write failure, permissions and directory authority.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D235

[curl cookie policy](https://curl.se/docs/http-cookies.html)

Inspected: Domain/path matching, secure localhost and optional PSL super-cookie rejection.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D236

[libcurl WebSocket client](https://curl.se/libcurl/c/libcurl-ws.html)

Inspected: HTTP/1 upgrade, frames/chunks/fragmentation, control frames, no extensions, ping/pong and callback/connect-only models.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D237

[libcurl WebSocket sending](https://curl.se/libcurl/c/curl_ws_send.html)

Inspected: Partial sent count, fragmented/partial frames and callback-context blocking.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D238

[libcsv parser/writer manual](https://raw.githubusercontent.com/rgamble/libcsv/master/csv.3)

Inspected: csv_parse/fini/free, default permissive versus STRICT+STRICT_FINI, callbacks, delimiter/quote and write functions.

Limits: Upstream rolling manual dated 20 August 2021, not a pinned current binary.

## Source D239

[libxml2 parsing and entity controls](https://gnome.pages.gitlab.gnome.org/libxml2/html/parser_8h.html)

Inspected: Tree/push/SAX interfaces, NOENT/NO_XXE, DTDVALID, NONET 2.15 change and max amplification default 5.

Limits: Rolling API; NO_XXE since 2.13, custom loader since 2.14, network-client removal 2.15. No absolute memory/time bound.

## Source D240

[tomlc17 TOML tree parser](https://raw.githubusercontent.com/cktan/tomlc17/main/README.md)

Inspected: TOML 1.1 claim, C17/C99/C++ compatibility, parse result, typed datum validation and toml_free; no encoder in recorded test run.

Limits: Rolling unpinned upstream README; upstream test statements are not tests executed here.

## Source D241

[zlib streaming and checksums](https://zlib.net/manual.html)

Inspected: 1.3.1 inflate/deflate Init2 wrappers, avail_in/out, terminal/error returns, End cleanup, gzip members and CRC32/Adler32.

Limits: Published 1.3.1 manual; no installed binary or benchmark.

## Source D242

[libarchive extraction policy](https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/archive_write_disk.3)

Inspected: archive_write_disk overwrite defaults, secure absolute/dotdot/symlink flags and SAFE_WRITES per-file staging.

Limits: Rolling upstream manual; extraction guard options are not a complete sandbox or automatic output/time quota.

## Source D243

[libarchive read/write/extract lifecycle](https://github.com/libarchive/libarchive/wiki/Examples)

Inspected: List contents, basic write, complete extractor and error handling: read_next_header/data, write_header/data, close/free and WARN/FAILED/FATAL.

Limits: Rolling maintainer examples, last edited 2025-12-22 in inspected view; simplified examples are not a secure extraction policy.

## Source D244

[ODBC query workflow](https://learn.microsoft.com/en-us/sql/odbc/reference/develop-app/step-3-build-and-execute-an-sql-statement?view=sql-server-ver17)

Inspected: SQLBindParameter, SQLExecDirect and SQLPrepare/SQLExecute.

Limits: Official ODBC documentation, SQL Server v17 view; provider conformance, diagnostics and deployment separate.

## Source D245

[SQLite runtime engine version](https://www.sqlite.org/c3ref/libversion.html)

Inspected: Library version/source ID versus header macros and matching qualification.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D246

[SQLite connection teardown](https://www.sqlite.org/c3ref/close.html)

Inspected: close BUSY retains connection; close_v2 zombie until children released; open-transaction rollback at destruction.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D247

[SQLite transaction modes/errors](https://www.sqlite.org/lang_transaction.html)

Inspected: BEGIN/COMMIT/ROLLBACK, deferred/immediate/exclusive, one writer, BUSY retry and journal-OFF limitation.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D248

[SQLite isolation](https://www.sqlite.org/isolation.html)

Inspected: Separate connections, shared-cache/read_uncommitted exception and WAL snapshots.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D249

[SQLite interruption scope](https://www.sqlite.org/c3ref/interrupt.html)

Inspected: Earliest opportunity, nearly finished operation may complete, connection lifetime and explicit-transaction DML rollback.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D250

[GLib ambiguous/gap time resolution](https://docs.gtk.org/glib/method.TimeZone.find_interval.html)

Inspected: STANDARD/DAYLIGHT distinction in ambiguous local time, -1 for nonexistent local time.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D251

[GLib GDateTime civil-time constructor](https://docs.gtk.org/glib/ctor.DateTime.new.html)

Inspected: g_date_time_new description: named zone, out-of-range NULL, gap rounding, standard-time fold choice and unref ownership.

Limits: Current GLib API; constructor since 2.26. Actual host time-zone database revision is not pinned by this page.

## Source D252

[OpenSSL incremental digests](https://docs.openssl.org/3.5/man3/EVP_DigestInit/)

Inspected: EVP_MD_fetch, Init/Update/Final/free, failure returns and invalid follow-up after failed initialization.

Limits: OpenSSL 3.5 documentation; algorithm selection is not keyed authentication/password hashing.

## Source D253

[Prometheus C instrumentation](https://github.com/digitalocean/prometheus-client-c)

Inspected: Archived repository, libprom counters/gauges/histograms/registries, POSIX pthreads and separate libpromhttp dependency.

Limits: Repository archived 2026-06-17; historical C11 provider, not maintained deployment recommendation.

## Source D254

[Prometheus C counter contract](https://raw.githubusercontent.com/digitalocean/prometheus-client-c/master/prom/include/prom_counter.h)

Inspected: new/destroy, label-count/value obligations and nonnegative counter additions/error returns.

Limits: Archived upstream header; no current-release qualification.

## Source D255

[Prometheus aggregation/cardinality guidance](https://prometheus.io/docs/practices/instrumentation/)

Inspected: Counters versus gauges, reset/rate semantics, each labelset costs a time series and application label budgeting.

Limits: Backend instrumentation guidance, not automatic enforcement by client libraries.

## Source D256

[Clang 20.1.0 toolchain](https://releases.llvm.org/20.1.0/tools/clang/docs/Toolchain.html)

Inspected: Introduction, tools pipeline and runtime-library boundaries.

Limits: Fixed 20.1.0; GCC-compatible driver on POSIX-like targets, not every target or language feature.

## Source D257

[Clang 20.1.0 cross compilation](https://releases.llvm.org/20.1.0/tools/clang/docs/CrossCompilation.html)

Inspected: Target triple, CPU/FPU/ABI options, sysroot and target dependencies.

Limits: Fixed 20.1.0; compilation is not target execution qualification.

## Source D258

[LLVM 20.1.0 lli](https://releases.llvm.org/20.1.0/docs/CommandGuide/lli.html)

Inspected: Description, force-interpreter, architecture override and library loading.

Limits: Fixed 20.1.0; host architecture only, not an emulator or sandbox.

## Source D259

[Emscripten building projects](https://emscripten.org/docs/compiling/Building-Projects.html)

Inspected: emcc/em++, output suffixes, standalone WASI initialization, libraries and ports.

Limits: Rolling 6.0.12-git development documentation inspected 2026-10-03; not an installed release qualification.

## Source D260

[GCC 15.2 link options](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Link-Options.html)

Inspected: static/static-pie, static-libstdc++, nostdlib and compiler support routines.

Limits: Target-dependent availability; linking options do not eliminate OS/ABI obligations.

## Source D261

[Microsoft x64 calling convention](https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-170)

Inspected: Calling convention defaults, parameter passing, returns and stack rules.

Limits: MSVC-170 documentation view inspected 2026-10-03; Windows x64 ABI, not ISO portability.

## Source D262

[Microsoft C interface DLL exports](https://learn.microsoft.com/en-us/cpp/build/exporting-c-functions-for-use-in-c-or-cpp-language-executables?view=msvc-170)

Inspected: C/C++ header linkage example and DLL import/export guidance.

Limits: MSVC-170 documentation view; a C interface does not standardize arbitrary C++ object layouts.

## Source D263

[Clang 20.1.0 OpenMP support](https://releases.llvm.org/20.1.0/tools/clang/docs/OpenMPSupport.html)

Inspected: GPU offloading, data-sharing modes, CUDA-device restrictions and implementation-status tables.

Limits: Fixed 20.1.0; supported OpenMP regions, not arbitrary host-program migration.

## Source D264

[LSP 3.17 WorkspaceEdit](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/workspaceEdit.md)

Inspected: documentChanges capabilities and abort/transactional/textOnlyTransactional/undo failure modes.

Limits: Versioned protocol text on rolling specification repository; capability contract, not a demonstrated client's implementation.

## Source D265

[LSP 3.17 TextDocumentEdit](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/textDocumentEdit.md)

Inspected: Optional version identifier, before/after document version and nonoverlapping edits.

Limits: Versioned protocol text; does not bind a whole build dependency graph.

## Source D266

[clangd protocol extensions](https://clangd.llvm.org/extensions)

Inspected: Force diagnostics generation and symbolInfo name/containerName/usr/id fields.

Limits: Rolling documentation inspected 2026-10-03; extensions may evolve or disappear.

## Source D267

[libclang cross-reference API](https://clang.llvm.org/doxygen/group__CINDEX__CURSOR__XREF.html)

Inspected: clang_getCursorUSR, spelling and display-name distinction; cross-translation-unit entity matching.

Limits: Rolling API documentation; arbitrary rename/move/compiler-version identity continuity not established.

## Source D268

[tang-hi clangd MCP tool declarations](https://raw.githubusercontent.com/tang-hi/clangd-mcp/main/server.py)

Inspected: Reference/context limits, workspace symbol limits and returned list/dictionary shapes.

Limits: Unpinned main inspected 2026-10-03; no execution or end-to-end C workspace qualification.

## Source D269

[tang-hi clangd MCP README](https://raw.githubusercontent.com/tang-hi/clangd-mcp/main/README.md)

Inspected: C/C++ bridge scope, prerequisites, HTTP MCP setup and tool inventory.

Limits: Actively developed unpinned main; README example prerequisite is a C++ workspace.

## Source D270

[tang-hi context analyzer](https://raw.githubusercontent.com/tang-hi/clangd-mcp/main/src/core/context_analyzer.py)

Inspected: find_references and search_symbols cap loops and return shapes, lines 280-337 and 458-481.

Limits: Unpinned main; downstream list bounds are not upstream query/time/memory bounds or completeness certificates.

## Source D271

[VS Code agent approvals](https://code.visualstudio.com/docs/agents/run/approvals)

Inspected: Manual/default permissions, per-tool approval, terminal rules and bypass/sandbox limitations.

Limits: Rolling documentation inspected 2026-10-03; configuration-dependent policy, not language security.

## Source D272

[Multi-SWE-bench study](https://arxiv.org/html/2504.02605v1)

Inspected: Sections 3.1.3-3.1.4, 5 and 6; Tables 4, 7 and 8 C/C++ columns.

Limits: Inspected v1 HTML (2025 paper); reported benchmark results, not locally reproduced or causal language comparisons.

## Source D273

[Multi-SWE-bench evaluation README](https://raw.githubusercontent.com/multi-swe-bench/multi-swe-bench/main/README.md)

Inspected: Evaluation patch/dataset inputs, container construction, configuration, final report and logs.

Limits: Rolling main inspected 2026-10-03; optional fuzzy patch override must be separately recorded.

## Source D274

[MCP Language Server README](https://raw.githubusercontent.com/isaacphi/mcp-language-server/main/README.md)

Inspected: C/C++ clangd configuration, rename/diagnostics tools, beta status and snapshot-test language list.

Limits: Unpinned main; documentation exposes separate tools, not mandatory validation-before-acceptance.

## Source D275

[schuay clangd MCP README](https://github.com/schuay/clangd-mcp)

Inspected: Claude/Gemini MCP-to-LSP architecture, tool mapping, requirements and canned-response test scope.

Limits: Experimental unpinned main; model-neutral protocol does not imply equal agent results.

## Source D276

[clangd crash troubleshooting](https://clangd.llvm.org/troubleshooting)

Inspected: Request, parse and background-index crash behavior; restart may repeat the crash.

Limits: Rolling operational guidance; no inspected bounded corruption-recovery qualification.
