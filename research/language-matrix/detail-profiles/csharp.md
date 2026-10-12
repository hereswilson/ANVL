# C# detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/csharp.md) · [Detail owner](../details/csharp.json)

Reviewed: 2026-10-12 UTC. Scope: Rolling C# specification with .NET 10 LinkedList API; Native AOT restrictions are deployment-specific. 2026-10-12 check: C# 14/.NET 10 is the released baseline; C# 15 preview (.NET 11 preview SDK) features inspected as D298-D299 and recorded as preview notes only.

Explicit semantic/library details; no assertion of all .NET packages or all compiler-version compatibility. Inspector runtime was not installed or executed. 2026-10-12 check: rechecked all 81 priority-family claims, every absent claim and version statements against the C# 14 and C# 15 (preview) feature pages; no support value changed; added preview-status notes to F03.variants, F03.exhaustiveness, F16.union_types, F02.labeled_exit and F11.extension_methods (D298-D299). Remaining priority unknowns (F04.intrusive_list, F07.once_callable, F07.continuations, F24.information_flow) left without a qualifying source. No execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | C# 9.1/12.24 permit ordinary locals, including var declarations, to be reassigned; replacing an object reference differs from mutating that object. | [D6](#source-d6), [D7](#source-d7) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | partial | Local const is compile-time restricted; ordinary foreach/using variables are read-only runtime bindings (13.9.5/13.14). readonly fields are not general readonly locals; ref readonly restricts referent writes but allows ref reassignment. None proves deep immutability. | [S2](../profiles/csharp.md#source-s2), [D7](#source-d7), [D8](#source-d8) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | C# 7.6/12.8.4 resolve ordinary names by enclosing declaration scopes; local functions capture enclosing locals, not arbitrary caller locals. | [D5](#source-d5), [D7](#source-d7), [D4](#source-d4) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | absent | Ordinary names are lexical (7.6/12.8.4). dynamic changes operation/member binding, not caller-local lookup; AsyncLocal.Value supplies ambient data through explicit object access, not dynamic identifier scope. | [D5](#source-d5), [D7](#source-d7), [D11](#source-d11) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | C# declaration-space rules permit hiding members but reject same-name locals in enclosing/nested block declaration spaces; disjoint sibling spaces can reuse names. Function declaration spaces have their own rules. | [D5](#source-d5) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | language | C# 9.4 requires locals definitely assigned before reads; branch, short-circuit and jump rules merge flow states. Default initialization of fields/array elements is distinct from local initialization and null-safety. | [D6](#source-d6) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | C# local const requires a constant expression (13.6.3/12.26); unlike readonly fields, it cannot hold arbitrary runtime-computed values. | [S2](../profiles/csharp.md#source-s2), [D7](#source-d7), [D8](#source-d8) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | C# 13.8 supplies if/else and switch statements; 12.21 supplies ?: and 12.12 supplies switch expressions. | [S2](../profiles/csharp.md#source-s2), [D7](#source-d7) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | C# 12.17/12.21 skip unneeded &&/\|\| operands and ?: arms. User-defined &&/\|\| use true/false operators; &/\| are not equivalent short-circuit replacements. | [D7](#source-d7) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Named methods and local functions accept parameters, return values and support direct calls; static local functions cannot capture enclosing locals. | [D4](#source-d4), [S2](../profiles/csharp.md#source-s2) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | C# 13.10.5 return exits its function early, after applicable finally/disposal. Throwing cleanup can prevent the pending return; return cannot leave finally. | [S2](../profiles/csharp.md#source-s2), [D14](#source-d14) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Named local functions can call themselves (documented factorial), and calls use ordinary name/access rules. This does not promise bounded stack usage or arbitrary recursion depth. | [D4](#source-d4), [D10](#source-d10) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | C# 12.24 simple assignment yields the converted RHS value, including property/indexer setters; chained assignments are expressions. Ref assignment is a separate reference-rebinding operation. | [D7](#source-d7) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | C# 12.4/12.6.2.3 evaluates operands/arguments left-to-right, including named arguments in source order; precedence/associativity do not reverse operand evaluation. Conditional operators may skip operands; assignment evaluates its target before RHS. | [D7](#source-d7) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | C# while tests before entering each iteration; an initially false condition runs no body. | [D13](#source-d13) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | language | C# do runs its body before testing; continue reaches the condition but break skips it (13.9.3). | [D13](#source-d13), [S2](../profiles/csharp.md#source-s2) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | C# for executes initializer once, then condition/body/iterator. Programmer-written < versus <= determines endpoint inclusion; there is no fixed numeric-range endpoint policy. | [D13](#source-d13) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | C# foreach accepts enumerable interfaces or the GetEnumerator/MoveNext/Current pattern. Array and ref iteration have specified rules; disposal follows the enumerator translation, unlike arbitrary manual loops (13.9.5). | [D13](#source-d13), [S2](../profiles/csharp.md#source-s2) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | C# documents for (;;) as unconditional repetition; break/return/throw can still stop it. | [D13](#source-d13) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | C# break exits the nearest enclosing loop or switch, not automatically an outer loop; intervening finally executes. | [D14](#source-d14), [S2](../profiles/csharp.md#source-s2) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | C# continue targets the nearest loop; for runs its iterator before retesting, do/while retest their condition. Intervening finally executes. | [D14](#source-d14), [S2](../profiles/csharp.md#source-s2) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | constructible | The official goto example exits nested loops to a label after them. C# has no labeled break/continue; a label on the loop itself restarts that statement rather than naming an exit. 2026-10-12: the C# 15 preview adds labeled break/continue on loops and switch; released C# 14 still lacks them. | [D14](#source-d14), [S2](../profiles/csharp.md#source-s2), [D299](#source-d299) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | C# break has no value operand (13.10.2); loops are statements. Iterator yield return yields an element, not a loop-exit result (13.15). | [S2](../profiles/csharp.md#source-s2), [D14](#source-d14) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | absent | C# return/call semantics do not guarantee bounded-stack tail calls. .NET10 JIT's opportunistic tail path has additional eligibility checks; IL tail. is a separate restricted platform facility, not a C# promise. | [S2](../profiles/csharp.md#source-s2), [D9](#source-d9), [D10](#source-d10) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | C# nested-loop examples use independent counters; local-name restrictions still apply. break/continue select the nearest target; goto supplies a separately labeled exit. | [D14](#source-d14), [D5](#source-d5) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | C# 13.9 loop grammars have no normal-exhaustion/else clause; an explicit flag or subsequent test is separate application logic. | [S2](../profiles/csharp.md#source-s2), [D13](#source-d13) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | Investigated C# 13.9 grammar and historical Spec# section 6.3: ordinary loops lack invariant/variant clauses; Spec# checks inferred/user loop invariants in its separate extension. Current C#/.NET10 compatibility and checked progress remain unresolved. Next inspect a named current verifier's supported dialect and termination rules; do not infer ecosystem absence. | [S2](../profiles/csharp.md#source-s2), [D12](#source-d12) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | language | C# 13.10.4 goto reaches in-scope labels in the same function, not into nested scopes or out of finally; target reads still require definite assignment. goto case/default are switch-restricted. | [S2](../profiles/csharp.md#source-s2), [D6](#source-d6), [D14](#source-d14) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | C# record class and record struct define nominal named products; positional declarations synthesize properties, construction and Deconstruct. Value equality does not imply deep immutability or a specified interop layout. | [D15](#source-d15) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | C# tuple syntax forms heterogeneous positional System.ValueTuple-backed value types, with optional element names and deconstruction. Fields are mutable and names do not establish distinct runtime tuple types. | [D16](#source-d16) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | partial | Derived record classes can carry different typed payloads and be discriminated by type/property patterns. This is a class-hierarchy encoding, not a closed sum declaration whose complete alternatives C# automatically knows. 2026-10-12: the C# 15 preview adds union types (public union Pet(Cat, Dog, Bird)) and closed class hierarchies; both require the .NET 11 preview SDK and are not credited as released support. | [D15](#source-d15), [D17](#source-d17), [D18](#source-d18), [D299](#source-d299) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | C# enums declare named constants of an integral underlying type. Values may exist without a named member (including default zero); a finite name list is not runtime exclusion of other underlying values. | [D19](#source-d19) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Tuple deconstruction and positional records' Deconstruct bind components. Positional patterns call a matching Deconstruct; ordinary user types can provide that method. Method bodies and returned references retain their own effects/lifetimes. | [D15](#source-d15), [D16](#source-d16), [D17](#source-d17) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | C# type, property, positional and list patterns select by structure; nested patterns compose. Property access/Deconstruct can compute or throw, so matching is not inherently a pure representation read. | [D17](#source-d17) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | The compiler warns for most nonexhaustive switch expressions; unmatched values throw SwitchExpressionException on modern .NET. List patterns do not receive all-missing-input warnings, and open class hierarchies are not a closed sum proof. 2026-10-12: in the C# 15 preview, switch expressions over union types are checked exhaustive across case types and closed hierarchies extend exhaustiveness checking; preview only. | [D18](#source-d18), [D299](#source-d299) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | A switch arm/case can append when to require a Boolean condition after pattern success. Guards can execute user code; a guarded arm is not unconditional coverage of its underlying pattern. | [D18](#source-d18) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Reference-type members can link their own family, as the inspected ImmutableStack<T> source's self-typed tail demonstrates. These are object references, not infinitely embedded value storage; shared/cyclic graphs are separate design choices. | [D23](#source-d23), [S14](../profiles/csharp.md#source-s14) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | with creates a record copy with selected init/set members replaced. Default record copying is shallow: reference-valued members remain shared. Custom record-class copying/validation is not a universal deep-copy or invariant-preservation promise. | [D15](#source-d15) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | partial | C# or combines alternatives in one pattern, but variables cannot be declared beneath either alternative. Binding-free alternatives work; repeating compatible payload declarations across branches does not establish a shared binding. | [D17](#source-d17), [D39](#source-d39) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | language | Property patterns invoke public getters and positional patterns call Deconstruct, allowing a computed abstraction without exposing fields. User code may have effects or throw; there is no general purity or stable getter-invocation-order guarantee. | [D17](#source-d17) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | C# arrays have fixed lengths after allocation; rank is part of the array type, lengths are per instance. Resizing requires a different array and does not rewrite every alias. | [D20](#source-d20) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | .NET10 List<T> stores elements in an internal array; exceeding capacity reallocates and copies. Mutations invalidate its enumerator, and no stable element-address or allocation-free append promise follows from the API. | [D2](#source-d2), [D3](#source-d3), [D41](#source-d41) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | Span<T>.Slice forms a view of contiguous memory rather than transferring ownership or deep-copying elements. Span is a ref struct with escape restrictions; slicing still requires valid bounds and does not extend an external memory owner's lifetime. | [D21](#source-d21) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | language | C# directly supplies rectangular arrays such as T[,] with rank/lengths and multidimensional indexing, separately from jagged T[][] arrays whose rows can vary or be null. | [D20](#source-d20) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | partial | ImmutableStack<T>'s inspected exact documentation-linked commit stores head plus one readonly tail and traverses that chain. This establishes a singly linked persistent representation at that commit; requested net10 docs exposed preview metadata and stable-v10 source retrieval failed. | [D22](#source-d22), [D23](#source-d23) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | .NET10 LinkedList<T> supplies separately allocated LinkedListNode<T> wrappers with Next/Previous. Detached nodes can be reused; a node cannot simultaneously belong to two lists. | [D1](#source-d1), [D40](#source-d40), [D44](#source-d44) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | LinkedListNode<T> is a sealed wrapper around Value, and pinned .NET10 LinkedList keeps links in that wrapper, not arbitrary user T. A documented provider with embedded user links and explicit membership/lifetime obligations remains unestablished; this is not ecosystem absence. | [D40](#source-d40), [D44](#source-d44) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | partial | The exact inspected ImmutableStack commit allocates a new head on Push and returns the shared tail on Pop, preserving previous versions. This is structural persistence, not deep element immutability; the stable-v10 representation/source-version gap remains. | [D22](#source-d22), [D23](#source-d23) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | .NET10 Dictionary<TKey,TValue> is a hash table using default/custom key equality. Hash quality affects lookup; mutable key equality/hash state is unsafe. No sorted or insertion-order contract is inferred. | [D24](#source-d24) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | .NET10 SortedDictionary<TKey,TValue> is a key-comparer-ordered search tree with O(log n) retrieval. Comparator-equivalent keys identify the same map slot; this is not insertion-order traversal. | [D25](#source-d25) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | .NET10 HashSet<T> supplies uniqueness via EqualityComparer<T>.Default or an explicit IEqualityComparer<T>. Equality/hash consistency and stable key state are caller obligations; uniqueness says nothing about traversal order. | [D26](#source-d26) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | LinkedList<T> provides AddFirst/AddLast and RemoveFirst/RemoveLast over its doubly linked structure. It is a named deque-capable collection, not a contiguous ring buffer; removals from an empty list reject. | [D1](#source-d1) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | .NET10 PriorityQueue<TElement,TPriority> is an array-backed quaternary min-heap. The lowest priority is dequeued first, with no FIFO guarantee among equal priorities; enumeration is not a sorted result. | [D27](#source-d27) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | language | Ordinary array indexing checks every dimension and throws IndexOutOfRangeException for an invalid index. Unsafe pointer indexing explicitly omits bounds checks and has undefined out-of-bounds behavior; arithmetic unchecked does not remove array checks. | [D7](#source-d7), [D42](#source-d42) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | List<T> add/modify/delete invalidates its enumerator; subsequent MoveNext/Reset throws InvalidOperationException. It is not intrinsically synchronized, nor is this a rule for every .NET collection or Span alias. | [D3](#source-d3) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Array.Fill<T> assigns the supplied T across an array/range. A reference T repeats the same object reference, not construction or deep copying; a per-index computation requires another operation or explicit loop. | [D37](#source-d37) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | Array.Sort reorders the existing array; failed completion leaves results undefined, not rolled back. The pinned generic helper swaps in-span with logarithmically bounded recursion and no element-sized scratch buffer; user callbacks can still allocate. | [D28](#source-d28), [D29](#source-d29) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | LINQ OrderBy(...).ToList() materializes a sorted list without reordering the source collection. Pinned .NET10 general path allocates source buffer, result storage, key arrays and index map; elements are shallowly copied and enumeration/selectors can have effects. | [D30](#source-d30), [D31](#source-d31), [D32](#source-d32) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | LINQ OrderBy guarantees original equal-key order. That guarantee belongs to ordered LINQ results, not Array.Sort/List.Sort or an arbitrary query provider. | [D30](#source-d30) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | standard_library | Array.Sort uses unstable introsort with documented O(n log n) time. Pinned generic helper uses bounded recursion/in-place swaps rather than an element-sized buffer; no claim of zero total allocations or atomic failure. | [D28](#source-d28), [D29](#source-d29) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | OrderBy accepts a key selector. In the pinned full-materialization path ComputeKeys caches one key per input per level; re-enumeration recomputes and terminal/specialized paths differ. Public API does not promise one universal invocation count. | [D30](#source-d30), [D31](#source-d31), [D32](#source-d32) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | Array.Sort accepts IComparer<T>/Comparison<T>: negative/zero/positive means before/equivalent/after in the chosen order. Comparisons require self-zero, consistent reverse signs and transitive ordering/equivalence; IComparable<T>.CompareTo explicitly states these laws, and Array.Sort names nonzero self-comparison as invalid. Inconsistency may be detected but is not fully validated; failed sorting need not preserve input. Double.CompareTo orders NaN below numbers and NaNs equal, unlike relational/equality operators. | [D28](#source-d28), [D29](#source-d29), [D43](#source-d43), [D45](#source-d45), [D46](#source-d46) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | List<T>.FindIndex performs a forward O(n) predicate scan, returning the first matching index or -1. Invalid search ranges reject; a throwing predicate is not converted into not-found. | [D38](#source-d38) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | standard_library | Array.BinarySearch requires the same sorted comparison order, takes O(log n), and can return any duplicate occurrence. A miss returns the bitwise complement of the next-greater insertion index, including length at the end. | [D33](#source-d33) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | partial | Array.BinarySearch exposes an insertion index only for absent values; a hit can be inside an equal run. It therefore does not directly supply duplicate-aware lower/upper boundaries, and a hit is not proof of either boundary. | [D33](#source-d33) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | ToLookup(x => predicate(x)) materializes Boolean-keyed groups, preserving source order within each group. This allocating LINQ partition leaves source order untouched; it is not an in-place partition, and predicates/enumeration can fail. | [D34](#source-d34) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | partial | Pinned .NET10 speed-optimized OrderBy.Take/ElementAt routes use partial quicksort/quickselect on buffered indices. Source states average O(n+k log k)/O(n), worst O(n^2), with O(n) buffers. These are implementation paths, not a public all-build complexity guarantee. | [D31](#source-d31), [D32](#source-d32) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | LINQ Distinct provides global default/custom-equality uniqueness, not adjacent-run compaction. Its public result is unordered; pinned v10 iterator yields first encountered representatives using a HashSet. Do not promote that observed survivor order to a portable API guarantee. | [D35](#source-d35), [D36](#source-d36) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | language | byte[]/Span<byte> hold arbitrary unsigned8-bit values separately from UTF-16 string text. Neither byte storage nor a binary span read implies a character encoding or successful Unicode validation. | [D66](#source-d66), [D20](#source-d20), [D61](#source-d61) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | language | C# string is immutable UTF-16 code-unit text and can contain unpaired surrogates; well-formed Unicode is not an invariant. A char or numeric index is not automatically a scalar or user-perceived character. | [S17](../profiles/csharp.md#source-s17), [D47](#source-d47) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | standard_library | .NET10 String.EnumerateRunes traverses Unicode scalar Rune values instead of char units. Pinned runtime v10.0.0 replaces invalid UTF-16 with U+FFFD while advancing; it does not prove original input valid or preserve invalid units losslessly. | [D48](#source-d48), [D49](#source-d49) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | partial | Modern StringInfo supplies extended-grapheme text elements rather than individual UTF-16 units. The net10 API page's historical Unicode8.0 wording and inspected generated data do not establish the exact .NET10 segmentation revision. User-perceived boundaries are available, but a reproducible Unicode-version qualification remains open. | [D50](#source-d50), [D47](#source-d47) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | standard_library | String.Normalize explicitly supplies FormC/D/KC/KD; invalid Unicode produces ArgumentException. String storage, ordinal equality and slicing do not implicitly normalize. IsNormalized's early false result is not a substitute for validating all later input. | [D51](#source-d51) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | language | C# interpolated strings embed expressions with optional alignment and format specifiers. Their conversion can use ordinary string formatting, FormattableString or custom handlers; the syntax alone is not a universal eager-evaluation or allocation-count promise. | [D52](#source-d52), [S17](../profiles/csharp.md#source-s17) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | .NET composite formatting exposes argument index, alignment and type/provider-sensitive formats, including numeric precision. Culture/provider and format string are explicit inputs; malformed or unsupported formats can fail. Formatting precision must not be confused with changing the arithmetic type's precision. | [D53](#source-d53), [D81](#source-d81) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | .NET Regex normally backtracks; NonBacktracking guarantees linear processing in input length but excludes features including backreferences/lookarounds and changes repeated-capture history. A configured MatchTimeout is approximate/check-based and throws RegexMatchTimeoutException; default can be infinite. Neither mode proves a universal pattern-compilation or whole-pipeline resource bound. | [D54](#source-d54), [D55](#source-d55), [D56](#source-d56) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | standard_library | BinaryPrimitives.ReadInt32LittleEndian consumes exactly four explicitly little-endian bytes from ReadOnlySpan<byte>; a shorter span throws ArgumentOutOfRangeException. Layout/length are selected per primitive operation, not inferred from machine endianness or a CLR object's native memory layout. | [D61](#source-d61) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | String.Substring uses UTF-16 start/count boundaries and throws ArgumentOutOfRangeException for invalid ranges. In-range slicing can split a surrogate pair or grapheme; caller-selected Rune/grapheme boundaries are a separate step. | [D58](#source-d58), [D47](#source-d47) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | String.IndexOf with StringComparison.Ordinal searches literal UTF-16 units without canonical normalization, returning a UTF-16 index or -1; empty search returns the applicable start position. Culture-sensitive/default overloads are different contracts and must not silently replace ordinal search. | [D57](#source-d57), [D47](#source-d47) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | String.Split's char/string separator overloads use literal delimiters, not regex; None retains empty fields, while RemoveEmptyEntries/TrimEntries alter them. It materializes an array and substring results rather than a guaranteed allocation-free view. String-array Join treats null members/separator as empty and returns empty for an empty collection; no exact allocation count is promised. | [D59](#source-d59), [D60](#source-d60) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | Parse/TryParse use explicit NumberStyles and culture providers; radix styles and accepted ASCII digits are type-specific. Malformed/out-of-range integers fail, but .NET10 Double.Parse can round overflow to infinity or an endpoint. G17(double)/G9(float) with invariant culture supports value round-trip, not NaN payload preservation; invalid styles can throw even in TryParse. | [D80](#source-d80), [D81](#source-d81), [D82](#source-d82) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | standard_library | A named CultureInfo's CompareInfo supplies linguistic rather than ordinal ordering. CompareInfo.Version exposes SortVersion FullVersion/SortId to detect collation-version changes; results still depend on selected ICU/NLS/OS/runtime data. A locale name alone is not a permanent sort-key or cross-machine equality guarantee. | [D64](#source-d64), [D57](#source-d57) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | standard_library | Encoding.GetEncoding selects a name/code page and explicit EncoderFallback/DecoderFallback; availability can require registered providers. Replacement/best-fit defaults are not strict validation. UTF8Encoding with throwOnInvalidBytes=true provides rejecting conversion, while the default UTF8 route can replace malformed data. | [D65](#source-d65), [D47](#source-d47) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | standard_library | Convert.FromHexString's string overload rejects odd length/nonhex characters. FromBase64String accepts standard alphabet and whitespace but requires valid padded length/placement (at most two final '='), throwing FormatException for malformed data. Results allocate byte arrays; these are binary-text encodings, not Unicode decoding. | [D62](#source-d62), [D63](#source-d63) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | C# specifies two's-complement sbyte/short/int/long at8/16/32/64 bits and native nint at32 or64 depending on platform. Small integral arithmetic commonly promotes to int; native-size types must not be treated as universally64-bit. | [D66](#source-d66) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | byte/ushort/uint/ulong provide8/16/32/64-bit unsigned ranges; char is16-bit and nuint is platform32/64. Arithmetic/bitwise/comparison operations exist with language promotions; unchecked wrapping versus checked failure is selected separately. | [D66](#source-d66), [D67](#source-d67), [D68](#source-d68) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | language | checked integral arithmetic/conversions produce OverflowException at runtime, while invalid constant computations are compile-time errors. It is a lexical/compiler-setting contract, not transitive checking of arbitrary called methods; decimal overflow and division failures have their own rules. | [D67](#source-d67), [D7](#source-d7) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | unchecked nonconstant integral add/subtract/multiply/conversion discard overflowing high bits; the ambient default can depend on compiler settings. Integer division by zero still throws DivideByZeroException. For int/nint/long MinValue divided by -1, specification12.13.3 leaves unchecked behavior implementation-defined: ArithmeticException (or subclass), or the left operand as result. Decimal overflow still throws. | [D67](#source-d67), [D7](#source-d7) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | platform_api | Sse2.AddSaturate exposes signed/unsigned8/16-bit Vector128 addition that clamps at lane endpoints. It requires a supported x86 SSE2 target (guard IsSupported); this is not a portable ordinary scalar overflow mode. Saturating conversion is a different operation from saturating arithmetic. | [D70](#source-d70), [D71](#source-d71) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | standard_library | .NET10 BigInteger supplies immutable arbitrary-precision integers rather than fixed-width overflow. Arithmetic/storage cost grows with magnitude and allocation can fail with OutOfMemoryException; arbitrary precision is not unbounded resources or constant cost. | [D69](#source-d69) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | C# float/double nominally use IEC60559 single/double formats with signed zeros, infinities and NaNs; floating operations do not raise integer-style arithmetic exceptions. The language specification permits wider intermediates and does not require subnormal support, so do not promote a particular .NET target's behavior to a universal C# bit-reproducibility guarantee. | [D66](#source-d66) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | language | C# decimal is a128-bit base-ten type with at least28-digit precision, not arbitrary precision. The specification rounds to nearest with ties-to-even when rounding is required; overflow and division by zero throw. Specification8.3.8 does not require signed zeros, infinities or NaNs; that is not a universal prohibition on such values. | [D66](#source-d66), [D67](#source-d67) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | third_party | PeterO.Numbers ERational author API supplies finite exact EInteger numerator/denominator arithmetic, subject to growing storage/cost; Create rejects zero denominator. It also represents NaN/infinities, so finite-rational scope is explicit and representation equality differs from numeric comparison. Rolling API inspected; release-to-page binding beyond the listed1.8.2 lineage remains unqualified. | [D83](#source-d83), [D84](#source-d84) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | standard_library | .NET10 System.Numerics.Complex supplies double real/imaginary components, arithmetic and transcendental operations. Its finite precision and NaN/infinite outcomes are floating-point contracts, not exact complex arithmetic or guaranteed algebraic identities under rounding. | [D73](#source-d73) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | standard_library | System.Numerics Vector<T> exposes supported numeric lanes with Count dependent on CPU/target; fixed Vector2/3/4 use float components. Hardware acceleration is runtime/target dependent and fallback is possible; lane APIs do not guarantee a specific instruction count, portable width or speedup. | [D72](#source-d72) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | For int/uint shifts the count is masked to low5 bits; long/ulong use low6, so negative/excessive counts are masked rather than rejected. >> sign-extends signed operands and zero-fills unsigned; C#11 >>> is logical. Small types promote before shifting; native integers depend on target width. | [D68](#source-d68), [D66](#source-d66) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | Math supplies roots/powers/log/trig: Sqrt(negative) and Log(negative) yield NaN, Log(0) negative infinity, and Sin(NaN/infinity) NaN; Pow has a separate special-value table. Sin documents underlying C-runtime/platform variation, so no universal correctly-rounded or bit-identical transcendental guarantee is inferred. | [D74](#source-d74), [D75](#source-d75), [D76](#source-d76), [D77](#source-d77) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | standard_library | LINQ Average defines a descriptive mean: empty nonnullable sequences throw InvalidOperationException; nullable empty/all-null sequences return null. Pinned v10 uses double accumulation for float and checked integral/decimal sums, with rounding/overflow/resource limits rather than exact-real accuracy. This establishes mean behavior, not sample/population variance or a quantile convention. | [D78](#source-d78), [D79](#source-d79) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Delegate values have checked parameter/return signatures and can be stored, passed or returned. Multicast delegates retain an invocation list, not merely one function pointer. | [D85](#source-d85) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Anonymous lambdas convert to compatible delegates or expression trees. A delegate executes the body when invoked; an expression tree is a representation, not automatically executed code. | [D7](#source-d7) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Non-static lambdas capture lexical variable instances, not value snapshots. Static lambdas cannot capture surrounding locals, parameters or this. | [D7](#source-d7) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Closures can assign captured variables; closures over the same instance observe shared state. Capture does not provide locking or safe concurrent mutation. | [D7](#source-d7) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Captured variables outlive the defining call: their lifetime extends at least until the retaining delegate/expression tree becomes eligible for collection. This does not prescribe a particular closure-object layout. | [D7](#source-d7) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Delegate types can appear in parameter and return positions. Multicast invocation runs entries in order, returns the last result, and stops on an uncaught exception; higher-order APIs must not assume a delegate represents exactly one callback. | [D85](#source-d85), [D7](#source-d7) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | third_party | language-ext v4 Prelude.curry converts a multiargument Func into nested typed unary functions. Calling an outer function binds that argument and returns the remaining callable; this is a named library mechanism, not automatic partial invocation in C# syntax. | [D94](#source-d94) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No type-level repeated-invocation restriction was established. Delegates remain invocable through aliases; Lazy<T> ExecutionAndPublication restricts factory initialization at runtime but does not consume its delegate type. A concrete linear/affine checker or provider contract needs separate inspection. | [D85](#source-d85), [D96](#source-d96) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | The inspected async/iterator suspension rules and TPL ContinueWith establish resumable compiler-managed work and scheduled callbacks, not user-captured first-class continuations with a defined replay multiplicity/dynamic extent. A concrete continuation provider and its stack/resource contract remain unverified. | [D86](#source-d86), [D95](#source-d95) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | language | foreach recognizes the enumerator pattern (or interfaces): GetEnumerator, MoveNext and Current. False from MoveNext signals exhaustion; generated iterator Current is unspecified before the first successful step or after exhaustion. | [S2](../profiles/csharp.md#source-s2), [D86](#source-d86) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | language | Iterator blocks with yield return suspend, preserving execution position and locals; calling the iterator method does not run its body immediately. Later MoveNext resumes it; completion, yield break or failure ends traversal and runs applicable finally blocks. | [D86](#source-d86) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | Enumerable.Select/Where defer element work until enumeration. Re-enumeration can repeat work and observe changed source state; this is not automatic caching, and argument validation or iterator allocation can still occur before the first element is demanded. | [D88](#source-d88), [D89](#source-d89), [D91](#source-d91), [D92](#source-d92) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | language | Query expressions use from/where/select and related clauses, translated to a method pattern before binding. Execution semantics belong to the selected provider: Enumerable laziness is not a guarantee for arbitrary query implementations. | [D7](#source-d7), [D88](#source-d88), [D89](#source-d89) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | language | C#8+ async iterators and await foreach use awaited MoveNextAsync and Current, with asynchronous disposal. WithCancellation/[EnumeratorCancellation] deliver a token; the producer must cooperate. Neither cancellation request nor an indefinitely pending step guarantees prompt exit. | [S2](../profiles/csharp.md#source-s2), [D87](#source-d87) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | language | foreach's finally disposes an applicable enumerator on break, return or failure; await foreach awaits applicable DisposeAsync. Generated suspended iterators run pending finally blocks on disposal. Abandoning a manually held enumerator is different, and cancellation must actually cause control to leave the traversal. | [S2](../profiles/csharp.md#source-s2), [D86](#source-d86), [D87](#source-d87) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | standard_library | Pinned dotnet/runtime v10.0.0 Enumerable code combines Where predicates and Select selectors and specializes Where-Select traversal. These concrete paths avoid nested iterator stages, not every query-provider pipeline or all allocations; iterator/delegate state can remain. | [D91](#source-d91), [D92](#source-d92) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Enumerable.Select is deferred. In inspected v10.0.0 ordinary enumeration it advances the source then calls the selector in traversal order, propagating failure. It returns an enumerable/iterator rather than allocating a complete result collection; separate materialization allocates storage. Other providers/optimized terminal paths need their own contract. | [D88](#source-d88), [D92](#source-d92) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Enumerable.Where is deferred. Pinned v10.0.0 traversal tests candidates in source order until a match, then yields it; predicate failure propagates and early consumer exit leaves later predicates uncalled. Order is the source's traversal order, not an ordering imposed on an unordered source. | [D89](#source-d89), [D91](#source-d91) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | Enumerable.Aggregate's inspected v10.0.0 implementation is a sequential left accumulation. Seeded empty input returns the seed (then applies any result selector); unseeded uses the first element and throws InvalidOperationException when empty. This is not PLINQ or permission to reassociate non-associative operations. | [D90](#source-d90), [D93](#source-d93) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Callers use parameterName: expression. Arguments evaluate in written left-to-right order, not parameter order; positional arguments after an out-of-position named argument are invalid. Naming alone does not make a parameter optional. | [S8](../profiles/csharp.md#source-s8), [D7](#source-d7) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Omission supplies the selected declaration's restricted default (constant or permitted value-type default construction), not an arbitrary expression run inside the callee. For statically bound calls, parameter correspondence uses the receiver's static-type declaration; virtual dispatch does not select a new default. | [S8](../profiles/csharp.md#source-s8), [D86](#source-d86), [D7](#source-d7) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | One final params parameter accepts an existing compatible collection or zero/more element-convertible arguments. C#13 extends older one-dimensional-array params to specified collection/span targets. Expanded calls construct the target collection; storage/allocation strategy is target/compiler-dependent, not always a heap array. | [S9](../profiles/csharp.md#source-s9), [D86](#source-d86) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | partial | An existing compatible collection can be the params argument; [..sequence] instead enumerates into a target-typed collection expression. Neither is general tuple/sequence unpacking across independent positional parameters. Normal-form array passing can alias the caller's array; collection-expression construction has its own evaluation/storage rules. | [S9](../profiles/csharp.md#source-s9), [D97](#source-d97), [D7](#source-d7) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | absent | The inspected C# parameter grammar has no declaration mode requiring an otherwise ordinary parameter to be named. Required and optional parameters may be supplied positionally or by name, subject to correspondence rules. | [D86](#source-d86), [S8](../profiles/csharp.md#source-s8) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | language | C# documents tuple return types and caller deconstruction as a multiple-result convention. The method returns one ValueTuple-based aggregate, with mutable public fields, not several independent return values; out parameters are a separate mechanism. | [D16](#source-d16) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | Class declarations combine instance/static fields and behavior; instances have reference semantics. abstract, sealed and access modifiers constrain construction and extension independently. | [D86](#source-d86) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Accessible overload-selected constructors, this/base chaining and ordered field initializers control construction; object initializers run afterward. Allocation can fail and thrown initialization exits propagate, not roll back prior effects. Base constructors can observe overridden behavior before derived construction finishes. | [D86](#source-d86), [D7](#source-d7) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | private restricts ordinary source access to the containing type's program text, including nested declarations; internal/protected combinations have different domains. Hidden fields can still be mutable; visibility is not an authority sandbox. | [D5](#source-d5) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | Accessible interfaces or classes can expose operations while private fields and inaccessible constructors hide representation and direct construction. A private nested implementation can be returned through an accessible interface; reflection authority is outside this source-access guarantee. | [D5](#source-d5), [D86](#source-d86), [D98](#source-d98) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | Ordinary value-type assignment and value-parameter passing copy the value; class references are copied without cloning objects. A copied struct's reference fields still alias their referents. ref/in/out parameters have separate aliasing rules; value semantics is not automatic deep immutability. | [D66](#source-d66), [D86](#source-d86) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | Predefined reference equality distinguishes identical objects from value equality; overloads/record equality can change == behavior. Object.ReferenceEquals provides a non-overridable identity test, but boxing value types creates objects rather than preserving a value's identity. | [D7](#source-d7), [D106](#source-d106) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Fields can contain component values or references without class inheritance. Value fields copy according to their types; reference fields may share objects. Composition by itself supplies no ownership or automatic component-disposal contract. | [D86](#source-d86), [D66](#source-d66) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Instance members use this explicitly or implicitly; static members have no instance receiver. Calls through a reference select overloads before virtual dispatch; struct receivers additionally follow value/ref receiver rules. | [D86](#source-d86), [D7](#source-d7) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | language | Property get/set/init accessors can run code behind field-like syntax; accessor accessibility and init-only construction restrictions are checked. Such syntax promises neither purity nor a stored field. | [D86](#source-d86), [D7](#source-d7) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | language | Extension methods are external static declarations used with receiver syntax; applicable real members take priority and extension selection is compile-time. C#14 extension blocks also provide extension properties/static members; this does not add virtual overrides or private access. 2026-10-12: C# 14 extension blocks confirmed on .NET 10; the C# 15 preview adds extension indexers. | [D99](#source-d99), [D7](#source-d7), [D298](#source-d298), [D299](#source-d299) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | User types declare supported operators selected by overload rules; arbitrary operator tokens are not extensible. C#14 additionally permits instance compound-assignment and increment/decrement operators; their mutation/resolution rules differ from traditional static operators. No algebraic law follows from declaration. | [D100](#source-d100), [D7](#source-d7) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | language | Applicable candidates and better-member rules select a unique signature; ambiguity fails at binding time. Ordinary calls bind statically; dynamic calls defer selection and possible errors to runtime. Return type alone does not distinguish ordinary method overloads. | [D7](#source-d7), [D86](#source-d86) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | language | A dynamically bound invocation can select overloads using multiple dynamic arguments' runtime types; non-dynamic subexpressions generally retain compile-time types, with a type-parameter exception. This is runtime overload binding with possible ambiguity/failure, not automatic multimethod dispatch for every ordinary call. | [D7](#source-d7) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | language | User indexers provide this[...] get/set/init or ref-get behavior; overload resolution chooses among parameter lists. Receiver then indices evaluate left-to-right. Accessors define bounds/failure behavior: user indexers need not inherit array bounds semantics. | [D86](#source-d86), [D7](#source-d7) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Interfaces declare operations separately from classes/structs implementing them; abstract members need reachable implementations. Instance mapping and static abstract constrained members are distinct mechanisms, not promises of behavior laws. | [D98](#source-d98), [S10](../profiles/csharp.md#source-s10) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | partial | C# interface conformance is nominal. ImpromptuInterface documents ActLike<T> adapting matching static/dynamic members to an interface through a generated proxy; it does not implicitly change the original object's declared type or establish stock-language structural conformance. | [D98](#source-d98), [D101](#source-d101) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | Default interface bodies supply reusable implementation on supporting runtimes. Most-specific mapping resolves inherited bodies or rejects ambiguity; default members do not thereby become ordinary class-declared members. | [D98](#source-d98) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | partial | ImpromptuInterface's ActLike<T> wraps preexisting objects behind preexisting interfaces using DLR/Reflection.Emit. This is explicit adapter identity and binding, not a global nominal conformance declaration; its net4.0/netstandard2.0 provider scope does not imply Native AOT support. | [D101](#source-d101), [S5](../profiles/csharp.md#source-s5) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | partial | C#11+ static abstract/virtual interface members and where constraints select operations using the supplied type argument, including generic math. This is type-constrained evidence, not a general orphan-instance declaration or globally inferred dictionary registry. | [S10](../profiles/csharp.md#source-s10), [D98](#source-d98) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | Each implemented virtual interface member requires a unique most-specific implementation; unresolved diamonds are errors, while explicit interface implementations can separate contracts. This is per-type mapping, not a guarantee of one implementation object or one extension method throughout a program. | [D98](#source-d98), [D99](#source-d99) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | third_party | FsCheck's author C# examples encode behavioral properties, generate cases, shrink counterexamples and integrate failures with tests. These are executable law checks, not universal proofs; interface/operator signatures alone do not establish the properties. | [D102](#source-d102) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Virtual/override and interface calls use checked abstractions to select runtime implementations. Nonvirtual calls and new member hiding follow different selection rules; dynamic keyword binding is a separate runtime-resolution mechanism. | [D86](#source-d86), [D98](#source-d98), [D7](#source-d7) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | An interface variable can hold different concrete implementing classes and call interface operations without naming their representations. This abstraction does not erase CLR generic argument identity; boxing a struct introduces a separate value-copy boundary. | [D98](#source-d98), [D66](#source-d66) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | partial | On dynamic .NET runtimes AssemblyLoadContext loads separately built assemblies after startup; Microsoft's plugin example uses a shared interface and dependency resolver. Native AOT explicitly excludes dynamic assembly loading and Reflection.Emit, so deployment profiles cannot be conflated. | [D103](#source-d103), [D104](#source-d104), [S5](../profiles/csharp.md#source-s5) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | partial | AssemblyLoadContext defines assembly version resolution and isolated dependency contexts, not arbitrary cross-version plugin compatibility. The documented shared interface assembly must retain type identity across host/plugins; version numbers do not prove API/behavior compatibility. Native FFI is a different boundary. | [D103](#source-d103), [D104](#source-d104) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | language | is tests/patterns and as support runtime-checked reference/nullable conversions; as returns null on incompatibility. An incompatible explicit reference cast throws InvalidCastException. User-defined conversion operators are separate from these built-in type tests. | [D7](#source-d7) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | platform_api | .NET10 MetadataUpdater.ApplyUpdate targets editable runtime assemblies. Executing methods keep existing IL; new executions use new IL. Supported edits depend on runtime, and unsupported deltas have no assembly/process-state guarantee; no general existing-state or active-frame migration is promised. | [D105](#source-d105) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | A class has one direct class base (object by default) and may implement multiple interfaces; eligible implementation is inherited under member accessibility rules. Constructors are not inherited. | [D86](#source-d86) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | Multiple interface bases can contribute default implementations; the unique most-specific rule rejects unresolved diamonds. A class still has one class base, so multiple class-state inheritance is not supplied. | [D86](#source-d86), [D98](#source-d98) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | override replaces an inherited accessible virtual/abstract/override member with matching signature, compatible covariant return and prescribed accessibility; sealed blocks further overrides. new hides instead. Compatibility rules do not prove behavioral substitutability. | [D86](#source-d86) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | partial | Default interfaces provide restricted mixin-like reusable behavior across unrelated implementors, with explicit conflict resolution; they do not add instance fields or class constructors. Extension members provide static-bound reuse, not stateful multiple-class inheritance. | [D98](#source-d98), [D99](#source-d99) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | third_party | ImpromptuInterface's documented generated interface proxy forwards calls/property access to a supplied static/dynamic object using DLR binding. This is a provider mechanism requiring runtime code generation, not language-level automatic delegation or a Native AOT guarantee. | [D101](#source-d101), [S5](../profiles/csharp.md#source-s5) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | partial | sealed forbids deriving from a class, while private constructors can restrict accessible construction chains. C# does not provide Java-style permits lists here; sealing a leaf does not close an otherwise public extensible interface/base or prove exhaustive subtype enumeration. | [D86](#source-d86), [D5](#source-d5) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | C# generic classes, structs, interfaces and delegates take type arguments; constructed types retain runtime generic identity rather than Java-style erasure. | [S15](../profiles/csharp.md#source-s15), [D66](#source-d66) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Methods, including interface methods, may declare type parameters independently of their containing type; callers instantiate those parameters subject to constraints. | [D86](#source-d86), [D98](#source-d98) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | var infers a fixed local type from its initializer; generic method inference derives arguments from call inputs before overload selection. Neither turns the local into dynamic. | [D108](#source-d108), [D7](#source-d7) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | C# method inference instantiates explicitly declared generic signatures; it does not infer polymorphic principal definitions across methods. Return type alone does not infer method type arguments. | [D7](#source-d7), [D86](#source-d86) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | where constraints check type relations/construction requirements; C#11+ static abstract interface members admit constrained operations. Satisfying signatures does not prove algebraic laws. | [D86](#source-d86), [S10](../profiles/csharp.md#source-s10) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | absent | C# generic parameter lists accept types, not non-type template values. Constants and static interface members do not change generic type identity into value indexing. | [D110](#source-d110), [D66](#source-d66) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | language | Interfaces/delegates declare out/in variance, with checked occurrence restrictions. Variance conversions concern reference-type arguments; ordinary generic classes are invariant. | [D98](#source-d98), [D85](#source-d85) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | platform_api | Microsoft's CLR account describes value-type-specific code and reference-type sharing. C# has no explicit/partial template specialization; this is not an instruction-count, AOT-layout or speed guarantee. | [D109](#source-d109), [D110](#source-d110) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Separate class declarations create distinct nominal types even with identical members; record value equality does not merge their type identities. | [D86](#source-d86) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | Tuple assignment uses arity and positional element conversions, ignoring element names. This structural case does not make arbitrary equal-shaped classes interchangeable. | [D16](#source-d16) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | third_party | OneOf<T0,...,Tn> supplies alternatives without a new application tag declaration; Match requires handlers for every alternative. It is a selected library representation, not built-in union syntax. 2026-10-12: C# 15 preview union types are a prospective built-in alternative; not released. | [D116](#source-d116), [D299](#source-d299) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | partial | Multiple where-interface constraints require simultaneous capabilities on T; C# does not expose a general A & B type expression. A composite nominal interface is another restricted alternative. | [D86](#source-d86), [D66](#source-d66) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | partial | Nullable value types represent absence at runtime and reject extracting absent Value. Nullable-reference annotations instead drive configurable flow warnings; suppression/unchecked inputs can still produce null. | [D111](#source-d111), [S3](../profiles/csharp.md#source-s3) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | language | Declaration/type patterns establish a refined local binding on successful paths; nullable flow analysis separately updates null-state warnings. This is not a proof about unchecked external values. | [D17](#source-d17), [S3](../profiles/csharp.md#source-s3) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | language | dynamic postpones operation binding/checking until runtime; invalid calls or conversions can fail there. Its runtime representation is object, not an erased promise that operations will succeed. | [D114](#source-d114), [D66](#source-d66) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | Tuple compatibility, OneOf remainder APIs and language-ext kind encodings were checked, but no open-row quantification/remainder-preserving extension contract was established. | [D16](#source-d16), [D116](#source-d116), [D115](#source-d115) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | absent | The inspected C# interface grammar admits nested type declarations, not an abstract type member chosen by each implementation. Explicit type parameters are not associated-type projection. | [D98](#source-d98) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | Generic inheritance and type patterns were inspected, but constructor-induced type-parameter equalities and elimination rules were not established. A nominal subclass or runtime type test alone is insufficient. | [D86](#source-d86), [D17](#source-d17) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | third_party | language-ext's K<F,A> represents application of a constructor witness F to A, enabling generic higher-kinded traits. This is an author-documented encoding, not native C# kind quantification. | [D115](#source-d115), [D110](#source-d110) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | partial | Passed interface objects may retain generic methods callable at different type arguments. Ordinary constructed delegates fix their type arguments; this object encoding is not unrestricted higher-rank lambda syntax. | [D98](#source-d98), [D85](#source-d85) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | Core C# type arguments are types, not ordinary values. Spec# adds contracts/non-null checking but the inspected project overview does not establish general value-dependent type formation. | [D66](#source-d66), [D117](#source-d117) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | partial | Historical Spec# extends C# with statically checked non-null types and invariant/contract verification. This is a separate research language/toolchain, not arbitrary refinement predicates enforced by current C#. | [D117](#source-d117) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | Constructed C# generics and language-ext K encode type application, but a user-defined type-function evaluator with a documented reduction/checking boundary was not established. | [D66](#source-d66), [D115](#source-d115) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | absent | C# reference aliasing/value copying do not enforce exactly-once use. SessionC#2020 dynamically detects channel reuse and explicitly lacks checking for discarded channels. | [D120](#source-d120), [D118](#source-d118) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | Spec#'s Boogie route generates verification conditions for an external prover; inspected material does not establish first-class C# proof terms checked by a documented kernel. | [D117](#source-d117), [D66](#source-d66) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | Core method/loop rules and Spec#'s verification overview do not establish a C# totality checker, supported decrease language or trusted escape-hatch policy. | [D86](#source-d86), [D117](#source-d117) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | third_party | SessionC#2020 encodes protocol states/duality in typed APIs. Reuse checks are dynamic, dropped channels unchecked, general deadlock freedom and prompt cancellation are not guaranteed. | [D118](#source-d118), [D119](#source-d119) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Namespaces and using directives organize/import source definitions; assemblies are separate deployment/reference units, not synonymous with namespaces. | [D107](#source-d107), [D113](#source-d113) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Type/member accessibility, including assembly-scoped internal, controls client naming; namespace declarations themselves cannot have access modifiers. | [D5](#source-d5) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Qualified names, using aliases, global:: and externally supplied extern aliases resolve collisions. Aliases do not create new nominal types or transitively import another file's aliases. | [D107](#source-d107) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | tooling | The C# compiler imports public type metadata via assembly References; reference assemblies allow compilation without method bodies. Runtime implementation/compatibility remains a separate obligation. | [D113](#source-d113), [D112](#source-d112) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | absent | C# namespace declarations have no module parameter/application syntax. Generic types or injected interface objects can parameterize code, but are not language-level namespace functors. | [D107](#source-d107) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | partial | Namespaces do not impose an initialization order; mutually referring types can coexist. Circular static constructors may observe default field values; arbitrary cyclic project builds are not established. | [D107](#source-d107), [D86](#source-d86) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | tooling | Reference assemblies independently expose API metadata/contracts for compilation and cannot execute. Source interfaces also separate callable contracts; neither implies a full source-level signature calculus. | [D112](#source-d112), [D98](#source-d98) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | absent | C# has no native consuming/affine ownership type: values, including ref structs, can be copied subject to escape rules. ref safety constrains where a reference escapes, not how many times a value may be consumed. | [D120](#source-d120), [D6](#source-d6) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | absent | Struct assignment copies values and class assignment copies references without invalidating the source. ref reassignment changes an alias, not ownership. Neither ref struct nor scoped introduces a general consuming move. | [D120](#source-d120), [D6](#source-d6) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | partial | in/ref readonly parameters and readonly references restrict writes through that access path; ref-safe-context rules bound escape. They do not freeze a referenced object's state or prevent a separate writable alias. | [D6](#source-d6), [S9](../profiles/csharp.md#source-s9) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | partial | .NET10 ReaderWriterLockSlim write mode excludes other cooperating readers/writers; the owning thread must enter and exit its lock mode. This is a library protocol, not a static exclusive-reference type: unguarded aliases remain possible. | [D6](#source-d6), [D120](#source-d120), [D132](#source-d132) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | language | Ref-safe-context/scoped rules reject safe-code reference escapes beyond permitted storage lifetime, including restricted ref-struct uses. These are static escape checks, not proof of unmanaged pointer validity or external native ownership. | [D6](#source-d6), [D42](#source-d42) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | partial | stackalloc storage has a method-invocation lifetime and safe Span access is checked. It is a stack allocation region, not a general grouped heap-arena ownership system; unsafe pointers can escape safety guarantees. | [D42](#source-d42) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Struct assignment/pass-by-value copies the value, including any reference-valued fields without deep cloning; class values copy references. These are ordinary copy semantics, not a derived Copy trait or implicit ownership transfer. | [D120](#source-d120) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | language | ref/out parameters refer to caller storage rather than copyback temporaries. ref requires prior definite assignment; out must be assigned before normal return. in supplies a readonly access path, not exclusive ownership. | [D6](#source-d6), [S9](../profiles/csharp.md#source-s9) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Readonly and ref-safe-context qualifications restrict writes and escapes for particular aliases. Other aliases may remain writable; these rules do not establish a global no-alias property or general static race freedom. | [D6](#source-d6), [D120](#source-d120) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | partial | using/await using perform specified disposal on lexical exit, including unwinding. C# finalizers are GC-scheduled callbacks, not deterministic object destruction when a local binding leaves scope. | [S2](../profiles/csharp.md#source-s2), [D127](#source-d127) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | partial | using declarations register disposal through the enclosing scope's end, in reverse declaration order; finally supplies a fixed cleanup body. These constructs cover resource cleanup, not a standalone arbitrary defer statement. | [S2](../profiles/csharp.md#source-s2) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | finally runs on normal and exceptional exit of the protected path. It is not a process-failure guarantee; abrupt failure in finally replaces the pending exception. | [S2](../profiles/csharp.md#source-s2) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | using lowers to disposal guarded by try/finally; null resources are not disposed, and acquisition precedes the protected body. await using extends this pairing to asynchronous disposal. | [S2](../profiles/csharp.md#source-s2) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | If disposal/finally throws while an exception is propagating, the cleanup exception replaces the prior one; no automatic Java-style suppressed-exception list is specified. Enclosing finally regions still follow normal unwinding rules. | [S2](../profiles/csharp.md#source-s2) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | language | await using awaits IAsyncDisposable.DisposeAsync completion on scope exit. Its parameterless ValueTask contract has no built-in cancellation token or deadline; suspension/failure are observable, and provider cancellation policy must be specified separately. | [S2](../profiles/csharp.md#source-s2), [D122](#source-d122) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | CancellationToken is cooperative. An observed cancellation exception unwinds using/finally, but requesting cancellation neither forces exit nor masks further cancellation/failure inside cleanup. Async disposal is awaited only when that exit path is reached. | [D123](#source-d123), [S2](../profiles/csharp.md#source-s2), [D122](#source-d122) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | platform_api | .NET CLR GC traces roots including stacks, statics and GC handles to identify reachable managed objects. Reclamation/compaction are runtime work, not C# scope exit or native-resource disposal. | [S4](../profiles/csharp.md#source-s4) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | platform_api | COM interop uses IUnknown reference counts; Marshal.AddRef/Release can manage them explicitly and must be balanced. This applies to COM interfaces/wrappers, not automatic reference counting of ordinary CLR object graphs. | [D129](#source-d129) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | platform_api | CLR root-graph tracing can reclaim an unreachable strongly connected graph; internal strong references do not make it a root. Root retention and finalization affect eligibility/timing, so cycles do not imply prompt disposal. | [S4](../profiles/csharp.md#source-s4), [D127](#source-d127) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | standard_library | WeakReference<T> permits collection of its target. TryGetTarget can recover a strong reference if still available; callers must handle failure rather than assume a weak handle keeps the object alive. | [D130](#source-d130) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | partial | .NET10 finalizer timing, order and thread are unspecified; resurrection is possible and ReRegisterForFinalize can request another invocation. SuppressFinalize disables pending finalization. This is not deterministic disposal or a process-shutdown cleanup guarantee. | [D127](#source-d127) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | standard_library | GC.TryStartNoGCRegion can reserve an allocation budget and report failure; it may first collect unless disallowed. Budgets include runtime allocations and regions cannot nest. Success is not an unlimited no-GC or real-time latency guarantee. | [D126](#source-d126) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | language | fixed prevents relocation of the pinned managed storage during its statement; resulting pointers are valid only for that interval. GC.KeepAlive instead extends reachability and does not itself promise a stable address. | [D42](#source-d42), [D121](#source-d121) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | unsafe permits unmanaged pointer types, arithmetic and unchecked indirection. The programmer owns bounds, alignment and lifetime obligations; dangling or invalid pointers are outside safe-reference checking. | [D42](#source-d42) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | platform_api | StructLayout Sequential/Explicit with FieldOffset/packing describes interop layout. For non-blittable Sequential types it governs marshalled layout, not necessarily managed layout; target widths and ABI rules still need matching. | [D128](#source-d128) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | platform_api | LibraryImport/DllImport invoke native entry points with declared marshalling/calling contracts. Native headers remain authoritative; widths, ownership and release must agree, commonly using SafeHandle. A C# declaration does not validate or stabilize an arbitrary foreign ABI. | [D121](#source-d121) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | platform_api | Interop can expose delegates as native callback pointers, but the pointer does not keep the delegate alive. Retained callbacks require a managed root for their entire native use and matching calling/type contracts, with coordinated unregister/release. | [D121](#source-d121) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | absent | Standard C# unsafe syntax provides pointers/function pointers and fixed storage, not inline target assembly with compiler operand/clobber constraints. Separately compiled native code is an interop alternative, not an embedded-assembly guarantee. | [D42](#source-d42), [D121](#source-d121) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | .NET10 Interlocked supplies atomic add/increment/exchange/compare-exchange; ordinary accesses mixed around them are not automatically protected. Volatile reads/writes provide acquire/release ordering, not selectable C++-style memory-order arguments or a total order of all volatile writes. | [D124](#source-d124), [D125](#source-d125), [D86](#source-d86) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | C#15.5.4 and .NET Volatile specify inter-thread acquire/release ordering, not a checked MMIO device-access contract. Inspected unsafe/native-interop routes do not establish device widths, side effects or bus barriers. B7 needs a target/provider specification before direct device access is claimed. | [D86](#source-d86), [D125](#source-d125), [D42](#source-d42), [D121](#source-d121) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | third_party | Cosmos gen3 documents bare-metal C# kernels as NativeAOT ELF with an integrated runtime and Limine on x64/ARM64. This is a rolling project-specific path, distinct from gen2 IL2CPU and standard .NET deployment, not a tested full-BCL guarantee. | [D131](#source-d131), [S5](../profiles/csharp.md#source-s5) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | language | unsafe declarations/blocks mark pointer operations, and fixed bounds pinning lexically. This makes the source boundary identifiable, but does not sandbox native callees or prove pointer/layout/lifetime correctness. | [D42](#source-d42), [D121](#source-d121) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | .NET 10 Nullable<T> represents a value type or no value through HasValue; Value on absence throws InvalidOperationException. This checked library representation differs from nullable-reference annotations, which do not wrap references in a runtime alternative. | [D133](#source-d133) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | third_party | language-ext's inspected v5-line Either<L,R> holds typed Left or Right alternatives; Fin<A> specializes errors. Failure-as-value is an explicit library protocol, not a requirement that all C# methods stop throwing exceptions. | [D134](#source-d134), [D160](#source-d160) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | C# exception propagation selects an enclosing handler by exception type and executes intervening finally blocks before entering it. Throw does not resume the failed statement or reverse earlier effects; uncaught-thread and finalizer outcomes have specification-specific limits. | [D135](#source-d135), [S2](../profiles/csharp.md#source-s2) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | partial | Ordinary C# has no Java-style checked throws declaration. The historical Spec# research extension adds checked exceptions as call contracts; that extension and compiler are not a guarantee of current C#/Roslyn or arbitrary .NET libraries. | [D135](#source-d135), [D136](#source-d136) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | third_party | language-ext Either.Bind/SelectMany forwards Left without invoking the successful-value continuation. It provides explicit typed failure composition, including query-syntax integration; exceptions thrown outside that protocol remain ordinary exceptions. | [D134](#source-d134) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | standard_library | .NET 10 Environment.FailFast terminates the process without executing active finally blocks or finalizers, distinct from ordinary System.Exception propagation. Its diagnostic reporting is platform-specific; it is not a recoverable panic handler or rollback facility. | [D137](#source-d137), [D135](#source-d135) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | constructible | A failure site can supply retry/use-value delegates to a recovery handler and invoke the chosen continuation before unwinding. Alternatively Nessos Eff can represent a recoverable request as Effect<T> and have a handler supply its resumed value. Neither construction resumes a CLR throw automatically. | [D138](#source-d138), [D139](#source-d139), [D135](#source-d135) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | System.Exception.InnerException preserves a structured cause supplied to the wrapping constructor and otherwise returns null. The chain is explicit stored information, not reconstruction of causal details that a caller omitted. | [D135](#source-d135) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | Historical Spec# extends C# with preconditions/postconditions, compiler-emitted runtime checks and Boogie verification conditions. This is a named research toolchain, not modern C# built-in checking; nullable contract attributes alone supply neither arbitrary postcondition proofs nor runtime checks. | [D136](#source-d136), [S11](../profiles/csharp.md#source-s11) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | partial | Historical Spec# supports object invariants and ownership-based pack/unpack boundaries, with static verification or inserted checks. Invariants may be temporarily opened during controlled mutation; this does not establish always-valid state for arbitrary current C# objects. | [D136](#source-d136), [D148](#source-d148) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | PurityAnalyzer checks selected annotated C# methods against its purity rules, including effectful calls. This is a limited effect constraint, not a complete effect-row type system; compiled-method annotations/configured purity tables are trusted and the author documents missed and false diagnostics. | [D140](#source-d140), [D141](#source-d141) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | partial | language-ext v5-line generic Monad<M>/K<M,A> abstractions preserve a chosen effect carrier, and Eff<RT,A> abstracts an injected runtime. This is library-level carrier/capability abstraction, not a closed checked set of all C# observable effects; arbitrary method bodies can escape that discipline. | [D160](#source-d160), [D138](#source-d138) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | third_party | Nessos Eff uses C# custom async machinery: await Effect<T> delegates interpretation to a handler, whose EffectAwaiter supplies the resumed result. The inspected handler examples define explicit operation interpretation, not universal interception of C# I/O or a checked effect row. | [D138](#source-d138), [D139](#source-d139) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | standard_library | .NET cancellation separates the CancellationTokenSource that may request cancellation from tokens that only observe it. Possession of the source controls this authority; a token is not cancellation authority. This local capability distinction does not remove unrelated ambient APIs or leaked source references. | [D123](#source-d123) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | partial | PurityAnalyzer emits diagnostics for effects in annotated methods and supports restricted local-mutation levels. The author's 0.6-era account explicitly admits false positives/negatives and trusted compiled-method metadata/configuration. This is useful bounded checking, not a sound universal purity proof for current C#. | [D140](#source-d140), [D141](#source-d141) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | SharpFocus's inspected C# route visualizes intra-method data dependencies, while Spec# specifies contracts/ownership; neither inspected contract establishes enforced confidentiality propagation or declassification rules for C# programs. A concrete policy-enforcing provider and its boundary remain unverified. | [D142](#source-d142), [D136](#source-d136) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | partial | Historical Spec#/Boogie generates logical verification conditions and uses an automated prover for annotated programs. Its concurrency extension supplies a restricted ownership/model account. Results depend on specification, modeled code and verifier/prover trust; no current .NET-wide proof guarantee is established. | [D136](#source-d136), [D148](#source-d148) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | language | C# await suspends its enclosing async function only when the awaiter is incomplete, registering a resumption delegate; GetResult obtains a value or throws. Custom awaiters must invoke that delegate at most once. Await itself creates neither a thread nor automatic cancellation. | [D7](#source-d7) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | .NET Task<TResult> represents eventual completion with a result, failure or cancellation; TPL continuation tasks can react to an antecedent. Such dependency edges alone do not enforce a lexical parent scope, sibling cancellation or rollback. | [D95](#source-d95), [D143](#source-d143) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | TPL AttachedToParent makes parent completion wait for accepted attached children and propagates their failures. Children are detached by default, and Task.Run denies attachment. This optional task relationship is not a universal lexical async scope or automatic shared cancellation policy. | [D143](#source-d143) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | standard_library | .NET 10 cancellation tokens propagate requests by copying/linking tokens and require listener cooperation through polling, callbacks or waits. OperationCanceledException can report observation; cancellation does not force termination, guarantee cleanup completion or undo earlier side effects. | [D123](#source-d123) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | standard_library | .NET 10 Task.WaitAsync returns a wait that completes with the task, timeout or supplied cancellation request. Timing out that wait does not itself stop the original operation; stopping work needs a separately observed cancellation contract and is not rollback. | [D144](#source-d144), [D123](#source-d123) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | standard_library | .NET 10 AsyncLocal<T> carries values with an asynchronous control flow rather than a fixed thread. Use immutable context values or synchronization for shared mutable referents: the generic container is not a deep-cloning or race-freedom guarantee. | [D11](#source-d11) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | partial | C# async functions and iterators preserve their specified suspended state and resume through awaiter/MoveNext protocols. They are asymmetric, compiler-managed suspension, not capture of arbitrary synchronous call stacks. Nessos Eff adds handler-driven transfer through that async machinery. | [D7](#source-d7), [D86](#source-d86), [D138](#source-d138) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | standard_library | .NET Channels.CreateBounded<T> with FullMode.Wait delays WriteAsync until capacity is available; TryWrite can fail immediately. DropNewest/DropOldest/DropWrite instead discard data, and unbounded channels provide no capacity bound. Producers must await the selected write protocol. | [D145](#source-d145) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | .NET exposes managed threads sharing process resources and memory, with scheduling supplied by the platform/runtime. Multiple threads do not make ordinary object access isolated or compound updates atomic; task-based concurrency also need not map one-to-one to threads. | [D146](#source-d146) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | System.Threading.Channels in the .NET shared framework supplies Channel<T> producer/consumer queues, readers/writers, completion and asynchronous waits. Capacity/full-mode and single-reader/writer promises matter; passing a mutable reference does not itself transfer exclusive ownership. | [D145](#source-d145) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | third_party | Akka.NET supplies actors with mailbox-driven private state and hierarchical lifecycles. The actor discipline requires not leaking mutable state or sending mutable shared objects; ordinary C# references can violate it. This provider is distinct from Microsoft's separately packaged Orleans. | [D152](#source-d152), [D154](#source-d154) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | partial | The 2005 Spec# concurrency extension enforces ownership-domain access through verification or inserted checks. It is a restricted research model/prototype, not ordinary C# alias confinement; native/reflection and unmodeled library behavior are outside the established boundary. | [D148](#source-d148) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | language | C# lock provides reentrant mutual exclusion with exception-safe release; C# 13/.NET 9+ recognizes System.Threading.Lock, otherwise Monitor is used. Await is forbidden in the body. Mutual exclusion covers participants using the same lock, not unguarded aliases. Monitor.Wait releases/reacquires its monitor; Pulse/PulseAll notify waiters, with predicates checked by the caller. | [D147](#source-d147), [S2](../profiles/csharp.md#source-s2), [D162](#source-d162) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | partial | The 2005 Spec# extension's statically verified ownership subset excludes data races under its stated concurrency/model assumptions. The prototype handled small examples; arrays and system-library specifications were future work. Runtime checks and Coyote schedule testing are not substituted for that all-executions result. | [D148](#source-d148), [D161](#source-d161) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | third_party | language-ext Ref<A> updates participate in MVCC transactions. Its documented atomic construction retries after conflicts; the v5 API retains transactional Ref/sync support. Snapshot versus serializable isolation differs, and repeated transaction bodies must not perform irreversible external effects. | [D149](#source-d149), [D150](#source-d150) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | standard_library | PLINQ AsParallel opts into parallel query execution over IEnumerable<T>; AsOrdered and cancellation/degree controls alter behavior. Operators may remain sequential and parallelization can be slower. This is a documented API, not a guarantee of speedup, source-order side effects or race-free delegates. | [D151](#source-d151) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | third_party | Akka.NET actors can exchange remote messages. Ordinary Tell/Ask delivery is at-most-once, with ordering per sender-receiver pair, not guaranteed receipt or business completion. Stronger acknowledgment/retry protocols must handle loss, duplicates and failed nodes explicitly. | [D152](#source-d152), [D153](#source-d153) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | third_party | Akka.NET parental supervision configures resume, restart, stop or escalation when a child fails. Restart recreates actor state but keeps its mailbox and does not reprocess the failing message. This resolves the previously unverified provider question without implying transactional recovery. | [D154](#source-d154) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | third_party | Akka.NET OneForOne/AllForOne strategies bound failure frequency and choose restart/escalation/termination; BackoffSupervisor adds delayed retries. Hooks affect child shutdown and restart. Mailbox survival and the failed-message rule prevent treating restart as universal operation replay. | [D154](#source-d154) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | third_party | Temporal's .NET SDK plus service persistence reconstructs workflow execution from Event History after worker failure. The durable boundary is the service history and compatible workflow definition, not arbitrary CLR stack state or an exactly-once guarantee for external Activity effects. | [D155](#source-d155), [D156](#source-d156) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | third_party | Temporal .NET replay checks history against workflow commands. Workflow code must avoid direct I/O, system clocks and default task scheduling; provider APIs supply deterministic alternatives. Patched/DeprecatePatch handle compatible branches, and replay testing exposes mismatches; arbitrary C# nondeterminism is not sandboxed away. | [D156](#source-d156) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | partial | Temporal enforces open Workflow ID uniqueness per active Namespace and Reject Duplicate for retained closed histories. This is explicit start deduplication bounded by policy/retention, not automatic exactly-once side effects in Activities; default closed-ID reuse permits another execution. | [D157](#source-d157) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | third_party | Akka.NET EventAdapters map persisted old events to current representations through FromJournal, including explicit version upcasts. Adapter configuration can produce zero or multiple events. This transforms persistent recovery state, not arbitrary running CLR frames or automatically correct schema migrations. | [D158](#source-d158) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | Akka.NET restart policies and Temporal history recovery were inspected as distinct recovery routes; neither establishes closure and convergence from a specified arbitrary-fault state set. A proved protocol tied to its implementation/fairness model is still needed before claiming self-stabilization. | [D154](#source-d154), [D155](#source-d155) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | partial | Akka.Persistence reconstructs actor state from a snapshot plus subsequent journal events; incompatible snapshots can be skipped if full events remain. Sequence-based recovery handles known stale derived state, not arbitrary semantic corruption or a generic external-view freshness detector. | [D159](#source-d159) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | C# specification 12.26 requires compile-time evaluation for its enumerated constant-expression forms and allowed primitive/enum/string/null/default values. It includes predefined operators, nameof and selected sizeof forms, not arbitrary method execution. Native-sized constants have specified restricted ranges; const is not a general compile-time evaluator. | [D7](#source-d7) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | tooling | Visual Studio2022 design-time T4 templates combine literal text with control/expression blocks to generate source before ordinary compilation. This supplies an installed tooling expansion step. Native C# #define only defines a Boolean conditional symbol and cannot assign replacement text or values. | [D163](#source-d163), [D170](#source-d170) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | Roslyn source-generation recipes emit source text and LeMP documents lexical substitution/quoted syntax, but the inspected contracts do not establish automatic capture-avoiding bindings. Targeted LeMP hygiene searches did not close that gap. B9 should retain explicit generated-name checks; reopen with a specified hygiene algorithm and nested same-name expansion counterexample. | [D164](#source-d164), [D165](#source-d165) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | tooling | Roslyn IIncrementalGenerator recipes inspect syntax/symbol-derived inputs and emit additional source through AddSource. The inspected cookbook demonstrates attribute-driven partial-method generation and AdditionalFiles transformation. Normal generators add source rather than rewrite original files; the rolling experimental pre-compilation phase is not assumed available in this claim. | [D164](#source-d164) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | tooling | The Roslyn incremental cookbook derives generated partial-method bodies from an annotated declaration and its containing type/symbols. System.Text.Json additionally generates JsonSerializerContext/JsonTypeInfo from [JsonSerializable(typeof(T))]. These are concrete compiler-tool derivations with provider rules, not arbitrary interface implementation or verified behavioral laws. | [D164](#source-d164), [D175](#source-d175) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | partial | C# compiler conversion of an expression lambda to Expression<TDelegate> builds a typed expression-tree representation for later interpretation/compilation. Statement lambdas, async/await and many newer forms are excluded. Manually assembled trees need their own validity checks; Native AOT interprets expression trees rather than generating runtime machine code. This is restricted typed staging, not general hygienic quotation. | [D166](#source-d166), [S5](../profiles/csharp.md#source-s5) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | partial | MSBuild2022 Exec.Timeout enforces a millisecond limit by terminating the task executable; its default means no timeout. This covers a generator launched as that external task, not in-process Roslyn generator fuel, global build termination, proof of termination, or guaranteed cleanup after forced termination. | [D167](#source-d167) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | partial | MSBuild build/restore/evaluation may execute arbitrary code. A host BuildKit network-disabled step can constrain that process; there is no per-generator file/process permission mechanism established here. | [D168](#source-d168), [D169](#source-d169) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | language | C# #if/#elif/#else/#endif select source before normal compilation according to Boolean symbols from #define or build DefineConstants. Symbols have no replacement values, and #define is not C-style textual substitution. Different configurations must each satisfy the resulting program rules. | [D170](#source-d170) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | standard_library | .NET reflection exposes Type, Assembly and MemberInfo inspection in ordinary managed deployments. MetadataLoadContext/CustomAttributeData can inspect attribute descriptions without constructing instances; ordinary attribute retrieval may run constructors. Native AOT/trimming preserves only the relevant closed-world metadata and constrains dynamic code. The inherited AOT-only partial label is narrowed to this named standard-library mechanism. | [D171](#source-d171), [D172](#source-d172), [S5](../profiles/csharp.md#source-s5) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | C# specification23 defines attributes on program entities with typed positional/named metadata and AttributeUsage restrictions. Values are resolved for storage at compilation; retrieving an attribute instance invokes its constructor and sets named members, which can throw. Structured metadata is therefore not inherently inert or proof of the annotated property. | [D172](#source-d172) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | partial | Microsoft.CodeAnalysis.CSharp.Scripting supplies the documented CSharpScript.EvaluateAsync/Compile/RunAsync workflow for runtime strings, diagnostics, references and globals. It is a separately supplied first-party package, not automatically the standard library. References/globals describe the compilation environment, not an authority sandbox; isolate untrusted execution separately. Native AOT disallows the dynamic loading/code-generation route. | [D173](#source-d173), [S5](../profiles/csharp.md#source-s5) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | standard_library | .NET10 ExpandoObject supports adding and deleting named properties, method delegates and events at runtime through dynamic binding or its IDictionary<string,object> view. This is an explicit dynamic object shape, not mutation of the declared fields of every C# class or static type-checking of all late-bound names. | [D174](#source-d174) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | standard_library | System.Text.Json source generation uses an explicit JsonSerializable type set and partial JsonSerializerContext, supplying JsonTypeInfo to serialization/deserialization calls. Runtime types hidden behind object-valued members require registrations. The generated metadata/optimization modes have provider-specific contracts; annotating a root type is not universal discovery of every runtime subtype or proof of wire-schema compatibility. | [D175](#source-d175) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | standard_library | .NET10 StackTrace exposes frames from the current caller or an exception and optionally source information. Debug symbols affect file/line detail, and the API explicitly warns that optimization transformations can omit expected calls. A trace is not a complete reconstruction of optimized physical frames or all locals. | [D176](#source-d176) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | Roslyn syntax APIs preserve incomplete source using missing/skipped tokens, but this does not establish a missing expression with a retained typing context or hole execution semantics. A targeted C# typed-hole/provider search did not yield an inspected contract. Keep B9 feedback conservative; reopen with a semantic hole API and a malformed-expression/expected-type witness, not IsMissing alone. | [D177](#source-d177) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | .NET 10 System.IO File/Directory APIs create, open, inspect, copy, move and delete host filesystem objects. FileAccess/FileShare govern requested access/sharing, not capabilities granted by a path; OS identity, ACLs and target filesystem still determine authority and failures. | [D196](#source-d196), [D199](#source-d199) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | .NET 10 Process starts and observes host processes, supports redirected streams and wait/kill APIs. Launch environment and OS permissions remain external. WaitForExitAsync cancellation ends the wait, not a promise to terminate the child; Kill(entireProcessTree:true) can skip inaccessible descendants or report partial failure. | [D209](#source-d209), [D210](#source-d210), [D211](#source-d211) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | .NET 10 System.Net.Sockets.Socket supplies TCP-style connections/listeners and connectionless datagrams with synchronous/asynchronous operations. Host protocol support, permissions and socket errors remain target constraints; an accepted send does not prove peer delivery. | [D266](#source-d266), [D213](#source-d213), [D214](#source-d214) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | partial | .NET 10 System.Net.Http supplies the client; ASP.NET Core 10 Kestrel plus routing supplies a first-party server in a separately selected shared-framework deployment. The server framework is not C# syntax or automatically present in every core-only .NET application. | [D221](#source-d221), [D231](#source-d231), [D230](#source-d230) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | standard_library | .NET 10 System.Text.Json parses/serializes JSON; comments and trailing commas require opt-in, with distinct ASP.NET web defaults for quoted numbers. Numeric target types matter: TryGetInt64 returns false for an unrepresentable integer and throws for wrong JSON kind. Options are not arbitrary-precision or malformed-input acceptance guarantees. | [D234](#source-d234), [D235](#source-d235), [D236](#source-d236) |
| [F30.database](../detail-features/f30.md#f30database) Database access | standard_library | .NET 10 System.Data.Common supplies provider-neutral DbConnection, commands and transactions. Microsoft.Data.Sqlite is a concrete, separately installed first-party ADO.NET provider; a native SQLite bundle or selected engine is additional deployment, not something DbConnection installs. | [D245](#source-d245), [D246](#source-d246), [D247](#source-d247) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | .NET 10 TimeProvider.System separates UTC wall time, local time zone and Stopwatch-based elapsed timestamps. TimeZoneInfo handles civil conversion; these values are not interchangeable. Target elapsed-clock and zone-data implementations must be recorded for reproducible comparisons. | [D255](#source-d255), [D259](#source-d259), [D258](#source-d258) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | standard_library | .NET 10 Random supplies seeded pseudorandom simulation; RandomNumberGenerator.Fill supplies cryptographically strong bytes. A deterministic seed is not secret entropy, and replay should pin the PRNG/runtime rather than infer a universal algorithm from the Random API name. | [D261](#source-d261), [D263](#source-d263) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | standard_library | .NET 10 cryptographic APIs use target-dependent native facilities, including Windows, OpenSSL and Apple implementations. The first-party cross-platform guide distinguishes algorithm/platform support. SHA-256 or random-byte API availability is not a blanket FIPS qualification, uniform provider version, browser capability or safe application protocol. | [D262](#source-d262), [D265](#source-d265), [D263](#source-d263) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | partial | First-party Microsoft.Extensions.Configuration/Options packages load JSON/environment and bind values; the inspected net10 example names 10.0.12 packages. Bind plus ValidateDataAnnotations/custom Validate and ValidateOnStart is a concrete runtime validation route. These external packages/framework components do not make unvalidated input statically typed. | [D250](#source-d250), [D251](#source-d251) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | partial | Microsoft.Extensions.Logging provides structured ILogger templates/fields and pluggable providers. Core console applications install the first-party Logging/Console packages; ASP.NET Core can supply them through its framework. Destination, formatting and trace correlation depend on provider/instrumentation choices, not merely the presence of ILogger. | [D252](#source-d252) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | standard_library | .NET 10 System.Text.Json encodes/decodes the named JSON format through declared types and configured metadata. Missing required properties throw JsonException; constructor-parameter requirements are an explicit option. Compatibility depends on field/type/options evolution, not CLR binary layout or automatic arbitrary schema migration. | [D236](#source-d236), [D234](#source-d234) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | standard_library | .NET 10 BufferedStream buffers byte I/O and closes its underlying stream when disposed. Stream.Read may be short or return zero at EOF; Write either completes or throws without returning a partial count, so failure is not rollback. Flush forwards buffers, not a general crash-durability guarantee; disposal/flush can fail. | [D207](#source-d207), [D208](#source-d208), [D267](#source-d267) |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | standard_library | .NET 10 Path.GetFullPath(path,basePath) resolves relative names against an explicit base using target rules, even for nonexistent files. Uri/path parsing and lexical normalization do not resolve symlink containment or establish authority; extraction must separately constrain the actual destination filesystem. | [D197](#source-d197), [D237](#source-d237) |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | standard_library | .NET 10 Directory enumeration is not ordered. EnumerationOptions selects recursion, maximum depth, inaccessible-entry handling and skipped attributes; explicitly skipping reparse points is a link policy, not automatic detection of every filesystem cycle. Access errors are surfaced or skipped according to policy; sort separately when order matters. | [D199](#source-d199), [D198](#source-d198) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | partial | .NET 10 Path.GetTempFileName creates a unique empty file and can fail with IOException; the old 65,535-file restriction was removed in .NET 8. Cleanup remains explicit. There is no portable private-permission claim here: UnixCreateMode is a separate creation option and is unsupported on Windows; qualify the actual temporary directory/ACL. | [D200](#source-d200), [D201](#source-d201) |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | partial | .NET 10 File.Replace exposes replacement/backup but not a universal crash-atomic transaction. Pinned Unix implementation performs checks/backup separately, then rename; Linux rename atomically replaces the target name within its filesystem scope. File.Move may copy/delete across volumes. Neither backup grouping, durability nor cross-filesystem atomicity follows. | [D203](#source-d203), [D202](#source-d202), [D204](#source-d204), [D205](#source-d205) |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | standard_library | .NET 10 FileSystemWatcher provides host notifications that can duplicate/coalesce and lose detail on buffer overflow. Moving a directory need not report each child. A consumer must treat notifications as invalidations, detect errors/overflow and reconcile by enumeration; no complete, exactly-once ordered journal is promised. | [D206](#source-d206), [D199](#source-d199) |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | partial | The first-party external System.CommandLine package supplies RootCommand, options, arguments, subcommands, parsing errors and help through its current tutorial API. It must be selected/deployed separately for a .NET 10 application; this is neither C# argument syntax nor an automatically installed core-library parser. | [D212](#source-d212) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | standard_library | .NET 10 Process redirects stdin/stdout/stderr. Its documented read/wait examples expose pipe deadlock; drain both output streams without assuming bounded capture. WaitForExitAsync cancellation is not child termination. Explicit Kill tree requests can miss permission-inaccessible processes, so disposal/cancellation is not verified whole-tree cleanup. | [D209](#source-d209), [D210](#source-d210), [D211](#source-d211) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | standard_library | .NET 10 Socket supplies Connect and Bind/Listen/Accept; sends/receives can be partial, requiring count-aware loops. ReceiveTimeout bounds synchronous receive only, defaults to infinite zero and expires with SocketException; send timeout and async cancellation are separate. Close/dispose releases the socket, not previously transmitted effects or guaranteed peer delivery. | [D266](#source-d266), [D213](#source-d213), [D272](#source-d272) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | standard_library | .NET 10 Socket datagram APIs preserve message-oriented receive operations and return peer endpoint/packet information. ReceiveMessageFrom fills a bounded buffer and returns flags; SocketFlags.Truncated represents a message larger than that buffer. Address-family/target errors remain possible, and truncation is not stream continuation or reliable delivery. | [D214](#source-d214), [D215](#source-d215), [D266](#source-d266) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | standard_library | .NET 10 Dns.GetHostAddresses uses OS getaddrinfo, including host-file/resolver policy; caching is not a portable fixed TTL contract here. Async overloads accept cancellation and an address-family filter and return candidates. Caller selection/retry remains explicit; a canceled task does not prove the underlying OS resolver immediately stopped. | [D217](#source-d217), [D216](#source-d216) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | standard_library | .NET 10 Uri parses components and provides escaping/unescaping and relative/base operations. Encoding a component is not equivalent to concatenating untrusted URI text. Parsing or base-path checks alone do not authorize a network target, resolve DNS rebinding, or constrain later redirects. | [D218](#source-d218) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | standard_library | .NET 10 SslStream uses target TLS facilities and OS-selected protocol defaults. TargetHost participates in hostname verification/SNI; empty targets need explicit validation. Default chains trust the machine's roots; CertificateChainPolicy.CustomRootTrust can replace that list. Root contents, native provider/ciphers and revocation/network policy remain target-specific; disabling validation is not portability. | [D219](#source-d219), [D220](#source-d220), [D262](#source-d262) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | standard_library | .NET 10 HttpClient sends requests and exposes HttpResponseMessage status, headers and content; HttpRequestMessage.Version defaults to HTTP/1.1. Other protocol negotiation depends on explicit handler/runtime policy. Transport completion does not mean a 2xx response or a successfully consumed application body. | [D221](#source-d221), [D222](#source-d222) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | partial | ASP.NET Core 10 Kestrel serves requests and minimal APIs register routes/handlers. Explicit body-size, connection and timeout options bound selected resources; they are not a universal application-work budget. Framework deployment, TLS/reverse-proxy configuration and production qualification remain separate from C# or core-only runtime availability. | [D230](#source-d230), [D231](#source-d231) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | standard_library | .NET 10 HttpClient ResponseHeadersRead permits streaming content instead of whole-body buffering. Its timeout and MaxResponseContentBufferSize stop applying at the documented header boundary; the sample supplies separate body cancellation/buffering policy and disposes the response. Consumer-paced reads are not a total byte bound or automatic cleanup of abandoned bodies. | [D224](#source-d224), [D208](#source-d208) |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | standard_library | .NET 10 SocketsHttpHandler owns reusable pools. MaxConnectionsPerServer bounds simultaneous TCP connections per documented server identity, not all HTTP streams/work. Idle reuse defaults to one minute; PooledConnectionLifetime rotates after the current request for DNS renewal. Dispose/drain content deliberately; connection limits do not bound total buffered bodies. | [D223](#source-d223), [D224](#source-d224), [D270](#source-d270), [D271](#source-d271) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | partial | .NET 10 HttpClient.Timeout defaults to 100 seconds; SocketsHttpHandler.ConnectTimeout defaults to infinite. ResponseHeadersRead ends the client's timeout scope at headers, so body reads need separate cancellation/deadlines. Canceling client work is not a guaranteed immediate end of remote processing or rollback; no total body deadline follows from header completion. | [D225](#source-d225), [D226](#source-d226), [D224](#source-d224) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | standard_library | .NET 10 redirect following is configurable; Authorization is cleared, but arbitrary custom headers and manually added Cookie are not uniformly stripped. Pinned handler rejects HTTPS downgrade, converts 301/302 POST to GET and 303 non-GET/HEAD to GET. Destination allowlists and custom-secret policy remain caller responsibilities. | [D227](#source-d227), [D228](#source-d228) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | standard_library | .NET 10 CookieContainer supplies a domain-aware in-memory jar; default total/per-domain capacities and size limits cause expiration/eviction. HttpClient handler policy uses this jar, unlike blindly forwarding a raw Cookie header. Disk persistence and full browser policy are not supplied by the container contract. | [D229](#source-d229), [D227](#source-d227) |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | partial | .NET 10 ClientWebSocket supplies client frames; ASP.NET Core 10 middleware supplies a separately deployed server route. EndOfMessage distinguishes fragments; callers must cap aggregate message bytes and pace reads. Only one concurrent send and one receive are supported per client. Explicit close/abort and application lifetime policy are required, not unbounded accumulation or Origin-as-authentication. | [D232](#source-d232), [D269](#source-d269), [D233](#source-d233) |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | third_party | CsvHelper 33.1.0 supplies culture/dialect-aware CSV reading/writing and quoting. Its default BadDataFound and MissingFieldFound callbacks throw; overriding them changes acceptance policy. Deferred GetRecords requires an open reader, and delimiter/newline/header choices must be recorded rather than assuming one universal CSV dialect. | [D242](#source-d242), [D243](#source-d243) |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | standard_library | .NET 10 XmlReader supports streaming XML with DtdProcessing.Prohibit by default. A null XmlResolver prevents external-resource resolution; enabling DTDs/resolvers changes authority. MaxCharactersInDocument counts expansion, defaults to unlimited zero, and throws XmlException when a configured bound is exceeded; parser presence alone is not an entity/budget policy. | [D239](#source-d239), [D240](#source-d240), [D241](#source-d241) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | third_party | Pinned Tomlyn 0.19.0 supports TOML 1.0 with ToModel/ToModel<T>, FromModel and syntax/validation diagnostics; table values and member-name conversion are library-defined. This external NuGet package is not .NET bundled support, and its contract must not be confused with the changed current v1/TOML 1.1 API. | [D244](#source-d244) |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | standard_library | .NET 10 GZipStream provides streaming gzip over DEFLATE with CRC corruption detection; bounded Stream.Read allows incremental consumption. These APIs do not impose an application-wide decompressed-byte budget. Callers must cap output/time and dispose streams; CRC is not authentication against a hostile producer. | [D238](#source-d238), [D208](#source-d208) |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | standard_library | .NET 10 ZipArchive reads/creates/updates ZIP entries. ZipFile extraction rejects lexical escape but follows existing destination-parent symlinks, can leave partial extraction on failure, and imposes no total entry/output quota. A controlled destination, explicit symlink policy and resource accounting remain caller obligations. | [D268](#source-d268), [D237](#source-d237) |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | standard_library | .NET 10 DbConnection and related System.Data.Common abstractions define provider-neutral connections, commands and transactions. Implementations such as Microsoft.Data.Sqlite require separate deployment; an abstract API does not install a driver, engine or guarantee every optional provider behavior. | [D245](#source-d245), [D246](#source-d246) |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | partial | Microsoft.Data.Sqlite is a first-party external SQLite binding, not a core-runtime engine. Its default SQLitePCLRaw native bundle or selected alternative determines the actual engine version/deployment. SQLite permits one pending writer; lock contention can time out. Async ADO.NET calls execute synchronously for this provider, not as asynchronous SQLite I/O. | [D246](#source-d246), [D247](#source-d247), [D248](#source-d248), [D249](#source-d249) |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | partial | .NET 10 DbConnection exposes transactions; Microsoft.Data.Sqlite documents commit/rollback, writer contention and isolation promotion to supported levels. Requested isolation is a minimum, not proof of arbitrary levels. Its async methods execute synchronously; cancellation must not be treated as rollback. Explicit provider-specific completion/failure handling remains necessary. | [D245](#source-d245), [D248](#source-d248), [D249](#source-d249) |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | .NET 10 TimeProvider timestamps use Stopwatch. Pinned runtime routes Unix timestamps through System.Native to CLOCK_UPTIME_RAW or CLOCK_MONOTONIC, and native Windows timing uses QueryPerformanceCounter. These elapsed clocks avoid wall-clock adjustment; suspend behavior and timestamp domains are target-specific, not portable cross-process or persisted absolute times. | [D255](#source-d255), [D256](#source-d256), [D257](#source-d257), [D258](#source-d258) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | standard_library | .NET 10 TimeZoneInfo conversion treats ambiguous local times as standard time and rejects invalid local times in the documented DateTime path; DateTimeOffset carries an unambiguous instant. Zone lookup depends on Windows registry/IANA configuration or ICU targets. Record actual host zone-data version; .NET 10 does not pin a universal rules database. | [D259](#source-d259), [D260](#source-d260) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | standard_library | .NET 10 RandomNumberGenerator.Fill supplies cryptographically strong bytes through target providers, distinct from Random. Pinned OpenSSL implementation throws a cryptographic exception if native generation fails, rather than silently falling back to a simulation PRNG. This is a named provider failure witness, not identical error timing on every target. | [D263](#source-d263), [D264](#source-d264), [D262](#source-d262) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | standard_library | .NET 10 SHA256.HashData hashes spans/arrays/streams; GZipStream uses CRC for format corruption checks. An unkeyed digest or checksum is not message authentication, a signature or password stretching. Algorithm/provider availability and an appropriate keyed/password scheme require separate contracts. | [D265](#source-d265), [D238](#source-d238), [D262](#source-d262) |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | standard_library | .NET 10 System.Diagnostics.Metrics.Meter records counters, gauges, histograms and observable measurements with tags. Aggregation/export occurs through listeners/collectors, not an automatically installed backend. Tag-cardinality policy and collector-specific limits must be chosen explicitly; instrumentation alone establishes no universal series-count, storage or latency budget. | [D253](#source-d253), [D254](#source-d254) |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | NuGet PackageReference records dependencies for transitive restore through .NET tooling. Restored assets can include analyzers and build props/targets, so resolving/installing packages is also a build trust boundary. This is package tooling with configured sources, not a source-language import system or assurance that packages are safe. | [D178](#source-d178), [D168](#source-d168) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | NuGet packages.lock.json records the resolved dependency closure; locked restore uses that state or fails when declarations require a change. The consuming root graph determines resolution, so a referenced library project lock does not dictate the application closure. Locking versions/content expectations is distinct from trusted-publisher policy. | [D178](#source-d178) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | .NET SDK builds projects/solutions and their dependencies; NuGet central package management can share PackageVersion declarations in Directory.Packages.props. By default only the closest such file is automatically imported, so nested files are not implicitly merged into one universal version policy. These are explicit shared build/dependency contexts. | [D179](#source-d179), [D180](#source-d180) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | tooling | C# Deterministic output requires the documented compiler, options, references, source/resource/analyzer inputs and relevant path/encoding/culture/runtime environment to match. Modern SDK compiler determinism does not make arbitrary MSBuild tasks or generator inputs pure. Reproducible whole builds must fix those additional inputs as well. | [D181](#source-d181), [D168](#source-d168) |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | The documented NuGet4.9+/VS15.9 Windows route enforces signatureValidationMode=require with trusted author/repository certificate fingerprints. Trust configuration and certificate rotation are operator responsibilities; accepting a trusted signer does not prove safe content. This resolves the inherited unknown for this concrete platform-scoped signature mechanism, not every feed or platform configuration. | [D182](#source-d182) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | partial | dotnet build --no-restore skips implicit restore but does not forbid task networking. With pre-provisioned assets/toolchains, host BuildKit network denial supplies the stronger offline execution boundary. | [D180](#source-d180), [D169](#source-d169) |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | tooling | NuGet Audit consumes advisory VulnerabilityInfo data, with configurable severities and suppressions. The inspected .NET10/NuGet7 documentation defaults net10-targeted audits to direct and transitive dependencies; older/default configurations differ. Missing feed data can produce warnings, not evidence of safety; coverage remains limited to reported and matched package vulnerabilities. | [D183](#source-d183) |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | partial | MSBuild dependencies are executable build inputs. Host BuildKit sandbox/network controls provide coarse isolation; no automatic per-task declared-file or authority enforcement was established. | [D168](#source-d168), [D169](#source-d169) |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | dotnet format (SDK6+) applies EditorConfig/default formatting and selected analysis fixes to projects/solutions; --verify-no-changes reports needed changes without applying them. It can restore, compile and run project analyzers, so formatting untrusted projects is not a passive text-only operation. .NET11-only switches are outside this claim. | [D184](#source-d184) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | tooling | .NET SDK Roslyn analyzers diagnose CAxxxx quality, reliability, security and performance issues beyond type errors; analysis is enabled by default for net5+ targets with a documented .NET10 rule set. EnableNETAnalyzers, severity and suppression settings control coverage. An analyzer warning set is not a proof of correctness. | [D185](#source-d185) |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | SDK10 dotnet test selects the documented VSTest workflow by default or Microsoft.Testing.Platform through global.json (MTP1.7+ required). Discovery/execution still depends on the chosen test framework/adapter and runner options. The command is orchestration tooling, not a guarantee that a project contains tests or that any have been run here. | [D186](#source-d186) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | tooling | The external FsCheck author quick start documents C# Prop.ForAll-generated arguments, QuickCheck, replay seeds and shrinking of failures. Generators and properties determine coverage; shrinking tries smaller failures and is not a global minimality theorem. Tests that loop require additional diagnosis, not an inferred successful property result. | [D102](#source-d102) |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | tooling | SharpFuzz supplies an AFL-based .NET fuzzing workflow with separate packages/native tooling and a concrete OutOfProcess.Run JSON-parser harness. The search uses the named fuzzer integration and stores crashing inputs; a harness may deliberately filter expected exceptions. Corpus coverage and a clean run do not establish correctness of all possible inputs. | [D187](#source-d187), [D195](#source-d195) |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | tooling | Visual Studio2022 supports breakpoints, stepping, run-to-cursor and variable inspection with execution control for C# programs. Observable source locations/frames depend on debug information and optimization, as the .NET stack contract warns. This is installed debugger/target support, not a portable source-language primitive. | [D188](#source-d188), [D176](#source-d176) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | tooling | Separately installed first-party dotnet-trace collects EventPipe runtime/GC events and managed stack samples using configured profiles/providers and target attach access. The current dotnet-sampled-thread-time profile samples threads, not only on-CPU execution; the old cpu-sampling name was removed as misleading. Sampling/GC allocation events are not exact accounting of every operation. | [D189](#source-d189) |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | Microsoft C# for VS Code uses an LSP server with Roslyn/Razor for type information, completion, navigation and diagnostics. It is an installed extension/service with a .NET install-tool dependency; it can run standalone from C# Dev Kit. This does not make LSP a C# language or standard-library feature. | [D190](#source-d190) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | tooling | Roslyn4.13 Diagnostic exposes identifiers such as CS1001, severity and a primary Location (possibly None); C# ErrorLog emits compiler/analyzer results as SARIF with a selectable schema version. Consumers can use those structured contracts while pinning compiler/analyzer versions; no forever-stable diagnostic text or rule set is promised. | [D191](#source-d191), [D192](#source-d192) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | MSBuild2022 skips targets using declared Inputs/Outputs timestamp mappings and output inference. The documentation warns that changes to the input list alone do not automatically invalidate a target. Correct dependency declarations matter: this reuse is not a guarantee that arbitrary hidden reads or generator changes are detected, nor a universal per-method incremental C# compiler. | [D193](#source-d193) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | Microsoft documents CSI as a C# command-line REPL powered by Roslyn Scripting, separate from .NET Interactive. Scripting samples also show typed evaluation, diagnostics and reusable state/code. These are installed tooling/package workflows, not a promise that every .NET SDK ships csi or that interactive snippets have restricted authority. | [D194](#source-d194), [D173](#source-d173) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | partial | .NET Native AOT compiles C#-produced IL before deployment to supported OS/architecture targets and includes required runtime components. No dynamic assembly loading or Reflection.Emit, trimming and generic-instantiation growth constrain programs; warnings/library annotations are not proof of whole-application compatibility. Experimental targets retain their documented status. | [S5](../profiles/csharp.md#source-s5) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | platform_api | The managed CLR path translates CIL methods into native code at execution time using a JIT. This is runtime behavior, not a C# language obligation; Native AOT has no runtime code-generation path, and Blazor's browser interpreter/Jiterpreter differs from the server CLR JIT. | [D273](#source-d273), [S5](../profiles/csharp.md#source-s5), [D278](#source-d278) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | platform_api | C# compilers targeting .NET emit CIL plus metadata consumed by the CLR execution boundary. Execution may use JIT, AOT or a target-specific interpreter; neither IL portability nor CLS compatibility supplies native dependencies or makes every deployment equivalent. | [D273](#source-d273), [S5](../profiles/csharp.md#source-s5), [D278](#source-d278) |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | tooling | Blazor .NET10 supports Wasm-hosted IL interpretation or publish-time RunAOTCompilation=true Wasm output. The SDK-specific wasm-tools workload uses Emscripten and has Python/toolchain requirements. Browser hosting, download size and unsupported platform APIs constrain deployment; Wasm AOT is not the Native AOT desktop target or arbitrary operating-system support. | [D278](#source-d278) |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | partial | Native AOT supports documented same-OS x64/Arm64 cross-architecture builds when the target native SDK/linker is installed. The guide explicitly excludes direct cross-OS compilation; VM/WSL builds are an alternative environment, not that guarantee. A successful RID publish is not execution or library/ABI qualification on the target. | [D274](#source-d274) |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | partial | Native AOT embeds required runtime libraries, avoiding a separately installed .NET runtime; this is self-contained deployment, not absence of OS/native-library dependencies. Platform/toolchain and trimming constraints still apply. A Native AOT shared library is self-contained too, but static-library publication is not officially supported. | [S5](../profiles/csharp.md#source-s5), [D275](#source-d275) |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | platform_api | The documented nethost/hostfxr native-host construction locates and initializes .NET, obtains a managed delegate and calls a static method within the native process. This API path supports framework-dependent deployments only; runtime configuration, native loader errors and host lifetime remain obligations. Self-contained applications and Native AOT shared libraries use different deployment contracts. | [D277](#source-d277), [D275](#source-d275) |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | tooling | Native AOT shared-library publication emits native exports for UnmanagedCallersOnly methods with EntryPoint. .NET10 requires static, non-generic methods with blittable arguments; explicit CallConvs or the platform convention determines the call boundary. Only shared libraries are officially supported and unloading is unsupported. This is a constrained C-callable ABI, not arbitrary managed-object or version-independent CLR layout. | [D275](#source-d275), [D276](#source-d276) |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | third_party | ILGPU is an external compiler/package targeting OpenCL or PTX GPU code. Its kernel guide requires static value-type code and explicit buffer/view transfers; reference classes, boxing, recursion and exception handling are rejected in kernels. Buffers are owned/disposed on the CPU. The setup tutorial is explicitly 1.0.0, so its presence is not fresh .NET10/driver compatibility or a universal C# GPU guarantee. | [D279](#source-d279), [D280](#source-d280) |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | platform_api | Blazor WebAssembly's .NET10 default executes C#-produced IL through a .NET interpreter implemented in Wasm, with partial Jiterpreter support, without requiring application AOT compilation. This is IL interpretation within a browser runtime, not direct C# source interpretation or a claim that the browser never compiles Wasm to native instructions. | [D278](#source-d278) |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | constructible | Microsoft's Roslyn tutorial constructs an immutable-tree refactoring from an explicit local type to var only after SemanticModel and SymbolEqualityComparer establish matching initializer/type symbols, skipping unsupported declaration forms. It is an inspected structure-aware, prechecked construction, not automatic validation of arbitrary model patches. Host admission, compilation/tests and behavioral review remain separate. | [D282](#source-d282), [D283](#source-d283) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | partial | VS Code documents text-only workspace edits as all-or-nothing, and its bulk-text path checks supplied expected model versions before applying tasks. This supports a conditional host editor-text transaction. Resource edits use weaker abort behavior, missing versions skip stale checks, and disk crash durability is not promised. Roslyn TryApplyChanges checks stale solutions but its sequential host callbacks alone do not prove atomic multi-file persistence. | [D289](#source-d289), [D290](#source-d290), [D291](#source-d291), [D292](#source-d292), [D283](#source-d283) |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | partial | Roslyn's inspected internal SymbolKey implementation resolves symbols across compilations using containing symbols, metadata names, arity and parameter types/ref kinds. It can return ambiguous candidates; local symbols and signature/rename changes have narrower stability. Encoded format version7 is checked, persisted keys are regenerable caches, and raw strings are not identity comparers. This is internal tooling evidence, not a supported public or permanent declaration-ID API. | [D281](#source-d281) |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | partial | Serena's C# LSP-backed tools select paths, symbols, depth/body inclusion and explicit match/character limits. Match overflow reports refinement information; overlength rendering reports omitted/shortened content instead of silently claiming completeness. This is an external tool contract, not a C# primitive: it does not cap server work, prove whole-project relevance, bound tokens, or guarantee the error notice fits an arbitrarily tiny cap. | [D284](#source-d284), [D285](#source-d285), [D286](#source-d286), [D287](#source-d287) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | partial | VS Code's Manual agent permissions can require user approval for tool/terminal actions while a separate sandbox constrains access, including during C# work. Configured auto-approval and Allow all alter that boundary; text proposals are not inherently harmless and terminal auto-approval is not a security boundary. No C# compiler type check is permission to execute, commit or publish. | [D293](#source-d293) |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | tooling | GitHub's .NET Actions example supplies a push/PR restore/build/test workflow and test-result artifacts. Authorized reruns retain the original commit/ref and original actor privileges. This can carry independently rerunnable patch checks, but mutable SDK/action/dependency/runner inputs must also be fixed; logs or passing tests alone do not prove general behavior or authorize merge. | [D294](#source-d294), [D295](#source-d295) |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | tooling | Roslyn Workspace.TryApplyChanges rejects a solution from another workspace or one whose originating content version is stale; unsupported changes can throw. VS Code separately checks supplied text-model versions. These are explicit admission checks, not a semantic proof or automatic freshness validation of tests, packages and external state; the host must bind that evidence separately. | [D283](#source-d283), [D290](#source-d290) |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | tooling | Serena supplies C# semantic retrieval/edit tools through MCP, with model orchestration outside the server and clients from multiple vendors. Provider-neutral transport is a concrete alternative to one-vendor agent integration; it is not evidence of equal model quality, identical client permission policies, offline operation of every chosen model, or zero backend dependencies. | [D284](#source-d284) |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | unknown | SWE-Sharp-Bench v1 reports 150 C# tasks, test-based resolution rates, model/agent comparisons and a two-hour limit; its author README lists run artifacts. The inspected paper/results overview does not establish measured task cost alongside correctness, so the exact conjunctive question remains open, not ecosystem absence. B8 should inspect pinned per-run cost/token/time artifacts or a separately reported cost study before making efficiency claims. | [D296](#source-d296), [D297](#source-d297) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | Serena's dispatch source restarts a terminated C# language-server backend and retries a call; Roslyn's workspace source supplies immutable snapshots and stale admission. Neither inspected route establishes tested recovery from the exact interrupted/corrupt derived-state fault model. Targeted Roslyn persistence-test searches/source routes did not establish that contract. B8 must compare a pinned restart/cache-corruption trace with a clean semantic rebuild, preserving source and grants, before counting bounded recovery. | [D288](#source-d288), [D283](#source-d283) |

## Source D4

[C# local functions](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/classes-and-structs/local-functions)

Inspected: Nested functions, lexical capture, recursive factorial and explicit returns.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D1

[.NET LinkedList<T>](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.linkedlist-1?view=net-10.0)

Inspected: Doubly linked nodes, Next/Previous, reusable nodes and collection count.

Limits: Selected documentary review; no execution or benchmark.

## Source D2

[.NET10 List<T>](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.list-1?view=net-10.0)

Inspected: Remarks specify resizable backing array, capacity management and API surface.

Limits: Selected documentary review; no runtime or benchmark execution.

## Source D3

[.NET10 List<T>.GetEnumerator](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.list-1.getenumerator?view=net-10.0)

Inspected: Mutation invalidates enumerator; enumeration not intrinsically thread-safe.

Limits: Selected documentary review; no runtime or benchmark execution.

## Source D5

[C# specification: declaration spaces and scopes](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/basic-concepts)

Inspected: 2026-10-03 rolling specification: sections 7.2 and 7.6, declaration spaces, block scope, before-declaration errors and nested-name restrictions.

Limits: Source-name rules, not dynamic dispatch or an audit of every compiler version.

## Source D6

[C# specification: variables and definite assignment](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/variables)

Inspected: 2026-10-03 rolling specification: sections 9.1-9.4, initial assignment states, branch/loop/jump and conditional-operator flow analysis.

Limits: Static language analysis; not nullable-reference validation or arbitrary functional proof.

## Source D7

[C# specification: expressions and evaluation](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/expressions)

Inspected: 2026-10-03 rolling specification: 12.3, 12.4, 12.6.2.3, 12.8.4, 12.12, 12.17, 12.21, 12.24 and 12.26; binding, ordering, selection, short circuit, value/ref assignment and constant expressions.

Limits: Assignment exceptions and overloaded conditional operators retain their individual rules; no execution.

## Source D8

[C# readonly contexts and referent mutability](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/keywords/readonly)

Inspected: 2026-10-03 rolling reference: field initialization/constructor assignments, readonly reference fields, structs/members and ref readonly contexts.

Limits: Not a general immutable-local declaration or deep-immutability guarantee.

## Source D9

[.NET10 IL tailcall prefix](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.tailcall?view=net-10.0)

Inspected: 2026-10-03: tail. instruction, frame removal, following call/ret restrictions and documented security/synchronized-method exceptions.

Limits: IL/platform facility, not C# emission or a source-language promise. Security caveat explicitly describes .NET Framework, not all .NET10 modes. Inspector command unavailable; documentation fallback, no dnx/install.

## Source D10

[.NET runtime v10.0.0 JIT call importer](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/coreclr/jit/importercalls.cpp)

Inspected: 2026-10-03 pinned v10.0.0: explicit/implicit tail-call candidate handling, empty-stack restrictions and opportunistic tail-call path with further checks.

Limits: Target/optimization-dependent implementation evidence, not a C# guarantee or whole-JIT audit; no build or execution.

## Source D11

[.NET10 AsyncLocal ambient data](https://learn.microsoft.com/en-us/dotnet/api/system.threading.asynclocal-1?view=net-10.0)

Inspected: 2026-10-03: ambient asynchronous-control-flow data and Value-based example contrasted with ThreadLocal.

Limits: Object/API access does not change C# identifier lookup. Inspector command unavailable; documentation fallback, no dnx/install.

## Source D12

[Specification and Verification: The Spec# Experience](https://www.microsoft.com/en-us/research/wp-content/uploads/2011/06/krml196.pdf)

Inspected: 2026-10-03 historical author paper: introduction and section 6.3 discuss the C# extension/verifier and inferred, frame-derived and user-written loop invariants checked across iterations.

Limits: Historical Spec# evidence does not establish current ordinary C# compatibility or a checked loop-variant/progress facility. No tool executed.

## Source D13

[C# iteration statement reference](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/statements/iteration-statements)

Inspected: 2026-10-03 rolling reference: for endpoint example/omitted condition, foreach enumerator pattern, ref iteration, while and do.

Limits: Language mechanisms and documented examples, not performance or universal collection cleanup.

## Source D14

[C# jump statement reference](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/statements/jump-statements)

Inspected: 2026-10-03 rolling reference: break, continue, return and goto, including nested-loop exit example and target restrictions.

Limits: No labeled break syntax; goto to a statement after loops is the documented multilevel construction.

## Source D15

[C# record declarations and updates](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/builtin-types/record)

Inspected: Record class/struct products, positional Deconstruct, inheritance and shallow with-copy; rolling reference, no preview union feature assumed.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D16

[C# tuple types](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/builtin-types/value-tuples)

Inspected: Heterogeneous ValueTuple-based value products, mutable fields, names and deconstruction.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D17

[C# structural and computed patterns](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/operators/patterns)

Inspected: Property/positional/list/type patterns, custom Deconstruct invocation and logical or patterns.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D18

[C# switch expressions](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/operators/switch-expression)

Inspected: when guards, most nonexhaustive expressions warned, unmatched runtime exception, list-pattern warning limitation.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D19

[C# enum values](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/builtin-types/enum)

Inspected: Named integral constants, underlying type, zero/default and values without a declared member.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D20

[C# array specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/arrays)

Inspected: 17.1-17.7: fixed instance lengths, rectangular rank and jagged element arrays, allocation and initialization.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D21

[.NET10 Span views](https://learn.microsoft.com/en-us/dotnet/api/system.span-1?view=net-10.0)

Inspected: Contiguous-memory view/ref struct, Slice methods and memory-origin/lifetime restrictions; Slice overload page separately inspected.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D22

[ImmutableStack API metadata](https://learn.microsoft.com/en-us/dotnet/api/system.collections.immutable.immutablestack-1?view=net-10.0)

Inspected: Push/Pop return new stack states; System.Collections.Immutable assembly. Requested net10 page rendered package11.0.0-preview.5.26302.115 metadata.

Limits: Version mismatch retained explicitly; this page alone is not .NET10 representation proof. No package installation.

## Source D23

[ImmutableStack exact source witness](https://github.com/dotnet/dotnet/blob/b0f34d51fccc69fd334253924abd8d6853fad7aa/src/runtime/src/libraries/System.Collections.Immutable/src/System/Collections/Immutable/ImmutableStack_1.cs)

Inspected: Readonly head/tail links, Push new node sharing this, Pop existing tail; recursive reference representation.

Limits: Exact documentation-linked commit; not represented as v10.0.0. Both raw and GitHub v10 routes failed, so stable-v10 structure qualification remains open.

## Source D24

[.NET10 Dictionary](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.dictionary-2?view=net-10.0)

Inspected: Hash-table representation, comparer/equality, key restrictions and order limits.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D25

[.NET10 SortedDictionary](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.sorteddictionary-2?view=net-10.0)

Inspected: Key-sorted binary tree, comparer ordering and logarithmic retrieval; distinct from insertion order.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D26

[.NET10 HashSet](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.hashset-1?view=net-10.0)

Inspected: Uniqueness and default/custom IEqualityComparer, capacity and equality operations.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D27

[.NET10 PriorityQueue](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.priorityqueue-2?view=net-10.0)

Inspected: Array-backed quaternary min-heap; equal priorities have no FIFO guarantee.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D28

[.NET10 Array.Sort](https://learn.microsoft.com/en-us/dotnet/api/system.array.sort?view=net-10.0)

Inspected: Unstable introsort, O(n log n), comparer/argument exceptions and undefined result when sorting does not complete.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D29

[.NET v10.0.0 array sort helper](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Private.CoreLib/src/System/Collections/Generic/ArraySortHelper.cs)

Inspected: IntrospectiveSort/IntroSort in-span swaps, depth bound/heapsort fallback, comparator exception translation.

Limits: Pinned implementation: logarithmically bounded recursion, no element-sized helper buffer on inspected generic path; not universal zero allocations, including user callbacks.

## Source D30

[.NET10 LINQ OrderBy](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.orderby?view=net-10.0)

Inspected: Deferred ordering, key selectors, custom comparison and stable equal-key result.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D31

[.NET v10.0.0 ordered enumeration](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Linq/src/System/Linq/OrderedEnumerable.cs)

Inspected: Source buffer, index map and cached ComputeKeys; stable tie index; PartialQuickSort/QuickSelect comments state average and worst-case costs.

Limits: Pinned implementation route, not universal callback count or public partial-selection complexity guarantee.

## Source D32

[.NET v10.0.0 ordered materialization and selection](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Linq/src/System/Linq/OrderedEnumerable.SpeedOpt.cs)

Inspected: ToList/ToArray buffer and result allocation; Take/Skip/ElementAt dispatch to partial sorting/selection; first-element linear specialization.

Limits: Speed-optimized implementation path only; build feature switches and other providers may differ.

## Source D33

[.NET10 Array.BinarySearch](https://learn.microsoft.com/en-us/dotnet/api/system.array.binarysearch?view=net-10.0)

Inspected: Sorted consistent comparison prerequisite, arbitrary equal occurrence, complemented absent insertion point and logarithmic search.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D34

[.NET10 ToLookup](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.tolookup?view=net-10.0)

Inspected: Materialized one-to-many groups, key selector and source order preserved within each group; Boolean predicate gives partition construction.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D35

[.NET10 Distinct contract](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.distinct?view=net-10.0)

Inspected: Deferred global uniqueness with default/custom equality; API explicitly calls result unordered.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D36

[.NET v10.0.0 Distinct iterator](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Linq/src/System/Linq/Distinct.cs)

Inspected: HashSet seen-elements iterator yields first encountered representative on inspected route, releasing enumerator and set at disposal.

Limits: Implementation observation, not stronger public occurrence-order guarantee or adjacent-run compaction.

## Source D37

[.NET10 Array.Fill](https://learn.microsoft.com/en-us/dotnet/api/system.array.fill?view=net-10.0)

Inspected: Assigns supplied T value across full array/range; reference values are repeated references, not repeated object construction.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D38

[.NET10 List.FindIndex](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.list-1.findindex?view=net-10.0)

Inspected: Forward linear predicate scan, first matching index and -1 not-found, range argument rejection.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D39

[C#9 logical pattern design result](https://raw.githubusercontent.com/dotnet/csharplang/main/proposals/csharp-9.0/patterns3.md)

Inspected: Accepted design result: variables cannot be declared beneath not/or; discussion of rejected repeated-binding alternatives.

Limits: Historical feature-design record corroborates rolling reference; proposal discussion is not itself new language authority.

## Source D40

[.NET10 linked-node ownership boundary](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.linkedlistnode-1?view=net-10.0)

Inspected: Sealed wrapper node with Value/List/Next/Previous; no user-class node inheritance.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D41

[.NET10 List capacity](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.list-1.capacity?view=net-10.0)

Inspected: Count/capacity separation and automatic internal-array reallocation/copy when growth exceeds capacity.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D42

[C# unsafe pointer indexing](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/unsafe-code)

Inspected: 24.6.4 pointer element access omits bounds checking; out-of-bounds behavior undefined.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D43

[.NET10 Double comparison](https://learn.microsoft.com/en-us/dotnet/api/system.double.compareto?view=net-10.0)

Inspected: CompareTo orders NaN below numbers and compares NaNs equal, unlike floating equality operators.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D44

[.NET v10.0.0 LinkedList node representation](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Collections/src/System/Collections/Generic/LinkedList.cs)

Inspected: Separate LinkedListNode value/link fields and list membership validation; reusable wrapper nodes, not embedding links directly in arbitrary T.

Limits: Pinned implementation inspection; does not establish a documented intrusive-list API across the C# ecosystem.

## Source D45

[.NET10 IComparer comparison signs](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.icomparer-1.compare?view=net-10.0)

Inspected: Returns section: negative, zero and positive indicate less, equivalent and greater in the selected comparison; custom order is permitted.

Limits: Primary API contract read during independent-review correction; not proof that arbitrary user comparers satisfy an ordering.

## Source D46

[.NET10 IComparable ordering obligations](https://learn.microsoft.com/en-us/dotnet/api/system.icomparable-1.compareto?view=net-10.0)

Inspected: Notes to Implementers: self-comparison zero, symmetric/transitive comparison equivalence, opposite signs on reversed unequal operands and transitive same-sign ordering.

Limits: Explicit obligations for IComparable<T>.CompareTo; Array.Sort documentation separately identifies nonzero self-comparison as an invalid comparer. No claim of runtime law enforcement.

## Source D47

[.NET Unicode text and scalar boundaries](https://learn.microsoft.com/en-us/dotnet/standard/base-types/character-encoding-introduction)

Inspected: UTF16 strings may contain unpaired surrogates; Rune versus grapheme, replacement versus strict UTF8 and StringInfo history.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D48

[.NET10 rune enumeration API](https://learn.microsoft.com/en-us/dotnet/api/system.string.enumeraterunes?view=net-10.0)

Inspected: Rune enumeration rather than UTF16 char iteration.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D49

[.NET v10.0.0 rune enumerator source](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Private.CoreLib/src/System/Text/StringRuneEnumerator.cs)

Inspected: MoveNext replaces each invalid UTF16 sequence unit with ReplacementChar.

Limits: Pinned implementation witness for malformed-input behavior, not all CLR versions.

## Source D50

[.NET10 text element segmentation](https://learn.microsoft.com/en-us/dotnet/api/system.globalization.stringinfo?view=net-10.0)

Inspected: Extended grapheme-cluster boundaries and text-element iteration.

Limits: Page historical Unicode8.0 wording does not establish current .NET10 segmentation data version.

## Source D51

[.NET10 string normalization](https://learn.microsoft.com/en-us/dotnet/api/system.string.normalize?view=net-10.0)

Inspected: FormC/D/KC/KD and invalid-Unicode ArgumentException.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D52

[C# interpolated expressions](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/tokens/interpolated)

Inspected: Embedded expressions, optional alignment and format specifier.

Limits: Rolling C# reference; no eager evaluation promise for arbitrary custom handlers.

## Source D53

[.NET composite formatting](https://learn.microsoft.com/en-us/dotnet/standard/base-types/composite-formatting)

Inspected: Format-item index/alignment/type-sensitive format and provider culture.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D54

[.NET regular-expression mode limits](https://learn.microsoft.com/en-us/dotnet/standard/base-types/regular-expression-options)

Inspected: NonBacktracking restrictions: no backreferences/lookarounds/balancing groups and changed repeated captures.

Limits: Only established .NET7+ NonBacktracking behavior used; .NET11 AnyNewLine material excluded.

## Source D55

[.NET10 regex mode complexity](https://learn.microsoft.com/en-us/dotnet/api/system.text.regularexpressions.regexoptions?view=net-10.0)

Inspected: NonBacktracking linear-time guarantee in input length.

Limits: Fixed pattern/mode contract, not universal pattern construction or end-to-end resource bound.

## Source D56

[.NET10 regex timeout](https://learn.microsoft.com/en-us/dotnet/api/system.text.regularexpressions.regex.matchtimeout?view=net-10.0)

Inspected: Default infinite unless configured; approximate check-based timeout and RegexMatchTimeoutException.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D57

[.NET10 literal substring search](https://learn.microsoft.com/en-us/dotnet/api/system.string.indexof?view=net-10.0)

Inspected: Ordinal comparison, UTF16 indexes, empty search and minus-one not-found result.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D58

[.NET10 substring boundaries](https://learn.microsoft.com/en-us/dotnet/api/system.string.substring?view=net-10.0)

Inspected: Start/count range checks and ArgumentOutOfRangeException.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D59

[.NET10 split behavior](https://learn.microsoft.com/en-us/dotnet/api/system.string.split?view=net-10.0)

Inspected: Literal separator overloads, empty entries, options and materialized array/string memory.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D60

[.NET10 join behavior](https://learn.microsoft.com/en-us/dotnet/api/system.string.join?view=net-10.0)

Inspected: String-array joining, null separator/members and empty collection behavior.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D61

[.NET10 explicit binary read](https://learn.microsoft.com/en-us/dotnet/api/system.buffers.binary.binaryprimitives.readint32littleendian?view=net-10.0)

Inspected: Exactly four little-endian bytes from ReadOnlySpan; too-short ArgumentOutOfRangeException.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D62

[.NET10 base64 decoding](https://learn.microsoft.com/en-us/dotnet/api/system.convert.frombase64string?view=net-10.0)

Inspected: Standard alphabet, whitespace, padded length and malformed-input FormatException.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D63

[.NET10 hexadecimal decoding](https://learn.microsoft.com/en-us/dotnet/api/system.convert.fromhexstring?view=net-10.0)

Inspected: String overload even-length/hex-character validation and FormatException.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D64

[.NET10 collation version identity](https://learn.microsoft.com/en-us/dotnet/api/system.globalization.sortversion?view=net-10.0)

Inspected: CultureInfo CompareInfo.Version, FullVersion/SortId and backend/version changes.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D65

[.NET10 named encoding and fallbacks](https://learn.microsoft.com/en-us/dotnet/api/system.text.encoding.getencoding?view=net-10.0)

Inspected: Named/code-page lookup, provider availability and explicit encoder/decoder fallbacks.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D66

[C# specification numeric types](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/types)

Inspected: 8.3 signed/unsigned widths, float/double exceptional values and extended precision latitude; decimal precision/rounding.

Limits: Language specification minimum guarantees; do not silently promote particular .NET hardware behavior.

## Source D67

[C# arithmetic overflow modes](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/operators/arithmetic-operators)

Inspected: Checked/unchecked integral behavior, constant diagnostics, decimal and division exceptions.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D68

[C# bitwise and shift operators](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/operators/bitwise-and-shift-operators)

Inspected: Masked int/long shift counts, signed/logical right shifts and promotion.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D69

[.NET10 BigInteger](https://learn.microsoft.com/en-us/dotnet/api/system.numerics.biginteger?view=net-10.0)

Inspected: Immutable arbitrary precision and growth/resource exhaustion.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D70

[.NET10 x86 saturating arithmetic](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.intrinsics.x86.sse2.addsaturate?view=net-10.0)

Inspected: SSE2 signed/unsigned8/16-bit Vector128 saturating addition.

Limits: ISA-specific intrinsic, not portable scalar overflow mode.

## Source D71

[.NET10 SSE2 availability guard](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.intrinsics.x86.sse2.issupported?view=net-10.0)

Inspected: IsSupported target/runtime guard.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D72

[.NET numerics vector scope](https://learn.microsoft.com/en-us/dotnet/standard/numerics)

Inspected: Vector<T> lane count depends on CPU; supported targets/acceleration and fixed float vectors.

Limits: No universal native instruction count or benchmark result; .NET rather than old Framework package scope.

## Source D73

[.NET10 Complex](https://learn.microsoft.com/en-us/dotnet/api/system.numerics.complex?view=net-10.0)

Inspected: Double components, arithmetic/transcendentals and NaN/infinite results.

Limits: Only double-based Complex contract used; unrelated future/preview metadata excluded.

## Source D74

[.NET10 Math.Sin](https://learn.microsoft.com/en-us/dotnet/api/system.math.sin?view=net-10.0)

Inspected: NaN/infinity behavior and underlying C runtime/platform precision variation.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D75

[.NET10 Math.Sqrt](https://learn.microsoft.com/en-us/dotnet/api/system.math.sqrt?view=net-10.0)

Inspected: Negative/NaN/infinite arguments and square-root result.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D76

[.NET10 Math.Log](https://learn.microsoft.com/en-us/dotnet/api/system.math.log?view=net-10.0)

Inspected: Zero/negative/infinite domain behavior.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D77

[.NET10 Math.Pow](https://learn.microsoft.com/en-us/dotnet/api/system.math.pow?view=net-10.0)

Inspected: Exponent/base special-value table, negative fractional powers and disabled floating exceptions.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D78

[.NET10 LINQ Average](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.average?view=net-10.0)

Inspected: Nullable versus nonnullable empty inputs, result types and overflow.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D79

[.NET v10.0.0 Average implementation](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Linq/src/System/Linq/Average.cs)

Inspected: Float accumulates double; checked integral/decimal sums and optimized paths.

Limits: Pinned implementation evidence, not exact-real or fixed-order summation guarantee.

## Source D80

[.NET numeric parsing policies](https://learn.microsoft.com/en-us/dotnet/standard/base-types/parsing-numeric)

Inspected: Parse/TryParse, NumberStyles radix/style and culture provider; ASCII digit recognition.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D81

[.NET numeric format/round-trip policies](https://learn.microsoft.com/en-us/dotnet/standard/base-types/standard-numeric-format-strings)

Inspected: G17 double/G9 single and round-trip formatting limits/history.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D82

[.NET10 floating parse range](https://learn.microsoft.com/en-us/dotnet/api/system.double.parse?view=net-10.0)

Inspected: Malformed-input FormatException and .NETCore3+ overflow to infinity or rounded endpoint.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D83

[PeterO.Numbers ERational author API](https://peteroupc.github.io/Numbers/docs/PeterO.Numbers.ERational.html)

Inspected: Exact EInteger numerator/denominator finite arithmetic; zero-denominator creation failure and extended NaN/infinity.

Limits: Rolling third-party author API inspected; release page lists1.8.2, but page-to-tag binding not established.

## Source D84

[PeterO.Numbers provider and releases](https://github.com/peteroupc/Numbers/releases)

Inspected: Author release list through1.8.2, alongside C# package homepage.

Limits: Version lineage context, not proof that rolling API equals a specific compiled package.

## Source D85

[C# delegate specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/delegates)

Inspected: Delegate declarations, typed invocation and immutable invocation lists; multicast order, last result and exception interruption.

Limits: Rolling Microsoft specification read2026-10-03; no compiler/CLR allocation or optimization qualification.

## Source D86

[C# class specification: parameters and iterators](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/classes)

Inspected: 15.6.2 parameter/default/params grammar;15.15 iterator creation, suspended state, MoveNext/Current/Dispose and finally rules.

Limits: Rolling specification including params collections; C#13+ collection extension distinguished from older array-only forms.

## Source D87

[Microsoft async-stream production and consumption](https://learn.microsoft.com/en-us/dotnet/csharp/asynchronous-programming/generate-consume-asynchronous-stream)

Inspected: IAsyncEnumerable/IAsyncEnumerator, MoveNextAsync/DisposeAsync, await foreach, EnumeratorCancellation and WithCancellation cooperation.

Limits: C#8+ async-stream language and platform protocol; token delivery is not guaranteed prompt cancellation or producer cooperation.

## Source D88

[Enumerable.Select .NET10 API](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.select?view=net-10.0)

Inspected: Deferred execution, selector/indexed overloads and enumeration-triggered result production.

Limits: Selected primary documentary inspection 2026-10-03; no runtime execution, installation or benchmark.

## Source D89

[Enumerable.Where .NET10 API](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.where?view=net-10.0)

Inspected: Deferred selection and predicate/indexed overloads.

Limits: Selected primary documentary inspection 2026-10-03; no runtime execution, installation or benchmark.

## Source D90

[Enumerable.Aggregate .NET10 API](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.aggregate?view=net-10.0)

Inspected: Seeded/unseeded/result-selector overloads and empty-unseeded InvalidOperationException.

Limits: Selected primary documentary inspection 2026-10-03; no runtime execution, installation or benchmark.

## Source D91

[dotnet/runtime v10.0.0 Enumerable.Where implementation](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Linq/src/System/Linq/Where.cs)

Inspected: Array/list/enumerable iterator MoveNext, predicate combination and WhereSelect specialization.

Limits: Pinned implementation scope, not all IEnumerable providers, IQueryable, PLINQ or a no-allocation/JIT guarantee.

## Source D92

[dotnet/runtime v10.0.0 Enumerable.Select implementation](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Linq/src/System/Linq/Select.cs)

Inspected: MoveNext selector evaluation, array/list paths and composed selectors.

Limits: Pinned implementation scope; no universal callback-count, query-provider or allocation guarantee.

## Source D93

[dotnet/runtime v10.0.0 Enumerable.Aggregate implementation](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Linq/src/System/Linq/Aggregate.cs)

Inspected: Complete112-line source: span/enumerator left traversal, initial/empty values, result selector and cleanup.

Limits: Pinned sequential Enumerable implementation, not ParallelEnumerable reassociation.

## Source D94

[language-ext v4 currying and partial application API](https://louthy.github.io/language-ext-v4/LanguageExt.Core/Prelude/Currying%20and%20Partial%20Application/index.html)

Inspected: Prelude.curry overloads from multiargument Func to nested unary Func; applying an outer argument leaves a typed callable.

Limits: Author v4 documentation line, no exact package lock or runtime qualification.

## Source D95

[Microsoft TPL continuation tasks](https://learn.microsoft.com/en-us/dotnet/standard/parallel-programming/chaining-tasks-by-using-continuation-tasks)

Inspected: Antecedent completion activates ContinueWith task; conditional activation, scheduling and cooperative cancellation.

Limits: Task continuation is a scheduled callback, not evidence for general stack capture/replay multiplicity.

## Source D96

[LazyThreadSafetyMode .NET10](https://learn.microsoft.com/en-us/dotnet/api/system.threading.lazythreadsafetymode?view=net-10.0)

Inspected: ExecutionAndPublication single-initializer locking, PublicationOnly alternatives and factory exception caching.

Limits: Initialization policy does not change the delegate type into a consuming callable.

## Source D97

[C# collection expressions and spread elements](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/operators/collection-expressions)

Inspected: C#12+ [..sequence] enumeration and target collection construction; spread is a collection element, not general call-argument unpacking.

Limits: Rolling reference; compiler may choose optimized storage, so no mandatory heap-array allocation is claimed.

## Source D98

[C# interface specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/interfaces)

Inspected: Sections19.4 and19.6: members/default bodies, most-specific implementation, interface mapping and explicit implementations.

Limits: Rolling specification inspected2026-10-03; runtime support and static abstract binding are separately scoped.

## Source D99

[C# extension members including C#14](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/classes-and-structs/extension-methods)

Inspected: External static extension declarations, extension blocks/properties, compile-time binding and member priority.

Limits: C#14 additions separated from earlier this-parameter extension methods; no private access or virtual override.

## Source D100

[C#14 operator overloading reference](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/operators/operator-overloading)

Inspected: Traditional supported overloads and C#14 instance compound assignment/increment/decrement declaration and resolution rules.

Limits: Rolling reference read2026-10-03; newer feature-specific rules supplement the consolidated specification's older static-operator grammar.

## Source D101

[ImpromptuInterface author README](https://github.com/ekonbenefits/impromptu-interface)

Inspected: ActLike<T> examples adapting static/anonymous/dynamic objects, DLR/Reflection.Emit forwarding and cached generated proxy types.

Limits: Author rolling README targets.NET4.0/netstandard2.0; no exact package lock/current.NET10 or Native AOT binary qualification.

## Source D102

[FsCheck author quick start](https://fscheck.github.io/FsCheck/QuickStart.html)

Inspected: C# Prop.ForAll examples, generated property checks, shrinking and QuickCheckThrowOnFailure test integration.

Limits: Rolling author documentation inspected2026-10-03, not exact package binary qualification; finite property tests are not universal proof.

## Source D103

[Microsoft .NET plugin loading tutorial](https://learn.microsoft.com/en-us/dotnet/core/tutorials/creating-app-with-plugin-support)

Inspected: Shared ICommand contract, custom AssemblyLoadContext/dependency resolver and duplicated PluginBase type-identity failure.

Limits: Dynamic .NET runtime workflow, not execution here or a universal versioned plugin ABI/security sandbox.

## Source D104

[Microsoft AssemblyLoadContext contract](https://learn.microsoft.com/en-us/dotnet/core/dependency-loading/understanding-assemblyloadcontext)

Inspected: One assembly per simple name per context, equal-or-higher version resolution, multiple contexts/dependency isolation.

Limits: Rolling modern.NET loader documentation, not arbitrary binary/behavior compatibility assurance.

## Source D105

[MetadataUpdater.ApplyUpdate .NET10](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.metadataupdater.applyupdate?view=net-10.0)

Inspected: Editable runtime assembly and supported delta constraints; active methods retain old IL, future executions use new IL, unsupported edits lack state guarantee.

Limits: Runtime-specific Hot Reload API; no automatic frame/state migration or execution qualification.

## Source D106

[Object.ReferenceEquals .NET10](https://learn.microsoft.com/en-us/dotnet/api/system.object.referenceequals?view=net-10.0)

Inspected: Non-overridable identity test and boxing/value-type caveat versus overloaded Equals/equality.

Limits: Object identity API; no uniqueness claim for interned strings or primitive values.

## Source D107

[C# namespaces specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/namespaces)

Inspected: 14.2-14.9: compilation units, namespace grammar, using/global/extern aliases.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D108

[C# local declaration inference](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/statements/declarations)

Inspected: Implicitly typed local variables and fixed compile-time type.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D109

[Microsoft CLR generic implementation account](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/generics/generics-in-the-run-time)

Inspected: Value-type specialization versus reference-type sharing and runtime metadata.

Limits: Microsoft runtime explanatory model, not universal JIT/AOT instruction/code-size guarantees.

## Source D110

[C# generics versus C++ templates](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/generics/differences-between-cpp-templates-and-csharp-generics)

Inspected: Non-type arguments, explicit/partial specialization and generic-parameter kind restrictions.

Limits: Core distinctions only; older operator illustration is not used to deny C#11 static abstract constraints.

## Source D111

[C# nullable value types](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/builtin-types/nullable-value-types)

Inspected: T?, HasValue/Value, absent extraction failure and conversions.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D112

[Microsoft reference assemblies](https://learn.microsoft.com/en-us/dotnet/standard/assembly/reference-assemblies)

Inspected: API-only metadata/contracts, compiler inputs and non-executable reference assemblies.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D113

[C# compiler assembly input options](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/compiler-options/inputs)

Inspected: References, aliases and AddModules; imported public type metadata.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D114

[C# dynamic reference-type behavior](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/builtin-types/reference-types)

Inspected: Dynamic binding, runtime invalid-call failure and object representation.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D115

[language-ext higher-kinded witness source](https://raw.githubusercontent.com/louthy/language-ext/main/LanguageExt.Core/Traits/K.cs)

Inspected: K<F,A>/K<F,A,B> documentation and interface declarations encode constructor application.

Limits: Rolling main source, no package version pin or binary qualification; native C# kind syntax is not claimed.

## Source D116

[OneOf author README](https://github.com/mcintyre321/OneOf)

Inspected: Generic alternatives, exhaustive Match handlers and TryPick remainder types.

Limits: Rolling author README, not installed/locked package or native C# union syntax.

## Source D117

[Microsoft Research Spec# overview](https://www.microsoft.com/en-us/research/project/spec/)

Inspected: Research extension: non-null types, contracts/invariants, compiler runtime checks and Boogie-generated verification conditions.

Limits: Historical separate language/toolchain, not current C#14 capability or a proof-term/totality certificate.

## Source D118

[Fluent Session Programming in C#](https://arxiv.org/pdf/2004.01325)

Inspected: Kimura/Imai, EPTCS314(2020), pp61-64: typed protocol APIs; p63 linearity, cancellation, deadlock and dropped-channel limits.

Limits: Selected PDF text pages1-4; screenshot route returned only a reference, not viewable pixels. No claim of current library/runtime qualification.

## Source D119

[SessionC# author repository](https://github.com/curegit/session-csharp/)

Inspected: Author project/PLACES2020 identity, typed fluent protocol APIs and limited session intervention.

Limits: Rolling project landing page; manuscript, not current binary behavior, supplies exact limitation claims.

## Source D120

[C# struct assignment specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/structs)

Inspected: 16.8.4: value copying versus reference copying; no consuming assignment rule.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D121

[.NET native interop best practices](https://learn.microsoft.com/en-us/dotnet/standard/native-interop/best-practices)

Inspected: LibraryImport/DllImport signatures and native headers; SafeHandle; GC.KeepAlive; retained delegate rooting.

Limits: Rolling Microsoft guidance, used with .NET10 API views; marshalling does not repair wrong ABI/lifetime declarations.

## Source D122

[.NET asynchronous dispose pattern](https://learn.microsoft.com/en-us/dotnet/standard/garbage-collection/implementing-disposeasync)

Inspected: IAsyncDisposable.DisposeAsync returns awaitable ValueTask; asynchronous cleanup pattern.

Limits: Library pattern; no automatic cancellation token or deadline in parameterless DisposeAsync.

## Source D123

[.NET cooperative cancellation](https://learn.microsoft.com/en-us/dotnet/standard/threading/cancellation-in-managed-threads)

Inspected: Token requests, listener cooperation and OperationCanceledException.

Limits: Cancellation is not forced termination, disposal completion, or cleanup masking.

## Source D124

[.NET10 Interlocked atomic operations](https://learn.microsoft.com/en-us/dotnet/api/system.threading.interlocked?view=net-10.0)

Inspected: Atomic increment/add/exchange/compare-exchange and restrictions of mixing non-atomic operations.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D125

[.NET10 Volatile ordering](https://learn.microsoft.com/en-us/dotnet/api/system.threading.volatile?view=net-10.0)

Inspected: Acquire reads and release writes restrict reordering for inter-thread communication.

Limits: No device-specific MMIO width, side-effect or bus-barrier contract established.

## Source D126

[.NET10 GC.TryStartNoGCRegion](https://learn.microsoft.com/en-us/dotnet/api/system.gc.trystartnogcregion?view=net-10.0)

Inspected: Reservation success/failure, optional full collection, total allocation budget including runtime allocations, and non-nesting.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D127

[.NET10 Object.Finalize](https://learn.microsoft.com/en-us/dotnet/api/system.object.finalize?view=net-10.0)

Inspected: Indeterminate scheduling/order/thread, resurrection, SuppressFinalize/ReRegisterForFinalize and unhandled-finalizer failure.

Limits: Legacy .NET Framework shutdown wording is not promoted to .NET10 shutdown guarantee.

## Source D128

[.NET10 StructLayoutAttribute](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.interopservices.structlayoutattribute?view=net-10.0)

Inspected: Sequential/Explicit, FieldOffset and packing; distinction between managed and unmanaged non-blittable layout.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D129

[.NET10 Marshal.AddRef](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.interopservices.marshal.addref?view=net-10.0)

Inspected: COM IUnknown reference counting; manual AddRef requires corresponding Release; count return can be unstable.

Limits: COM interop mechanism, not automatic reference counting for the CLR managed heap.

## Source D130

[.NET10 WeakReference<T>](https://learn.microsoft.com/en-us/dotnet/api/system.weakreference-1?view=net-10.0)

Inspected: Weak target may be collected; obtaining a strong target reference and TryGetTarget.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D131

[Cosmos gen3 bare-metal C# design](https://github.com/CosmosOS/Cosmos)

Inspected: Author README: NativeAOT kernel ELF, integrated runtime, Limine boot and x64/ARM64; distinguishes gen3 from gen2 IL2CPU.

Limits: Rolling author project snapshot, not tested deployment, complete BCL or standard C#/.NET freestanding guarantee.

## Source D132

[.NET10 ReaderWriterLockSlim exclusion contract](https://learn.microsoft.com/en-us/dotnet/api/system.threading.readerwriterlockslim?view=net-10.0)

Inspected: Remarks/lock states and C# cache example: exclusive write mode against cooperating readers/writers, managed thread affinity and try/finally exit.

Limits: Dynamic library locking, not static borrowing or prevention of access outside the lock protocol. No runtime execution.

## Source D133

[.NET 10 Nullable<T>](https://learn.microsoft.com/en-us/dotnet/api/system.nullable-1?view=net-10.0)

Inspected: HasValue, Value failure and nullable value-type representation.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D134

[language-ext v5-line Either API](https://louthy.github.io/language-ext/LanguageExt.Core/Monads/Alternative%20Monads/Either/index.html)

Inspected: Left/Right, Bind/SelectMany and early-out forwarding.

Limits: Rolling generated author API; v5-line carrier forms, no installed package qualification.

## Source D135

[C# exception specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/exceptions)

Inspected: 22.1-22.5 throw, handler search, finally transfer, cause chains and uncaught limits.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D136

[Microsoft Spec# research project](https://www.microsoft.com/en-us/research/project/spec/)

Inspected: Historical language extension, checked exceptions, contracts/invariants, runtime checking and Boogie VCs.

Limits: 2004-2006 research architecture; not a current Roslyn/.NET 10 capability guarantee.

## Source D137

[.NET 10 Environment.FailFast](https://learn.microsoft.com/en-us/dotnet/api/system.environment.failfast?view=net-10.0)

Inspected: Immediate process termination, no active finally/finalizer execution and platform diagnostics.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D138

[Nessos Eff author README](https://github.com/nessos/Eff)

Inspected: C# custom async effects, handler-supplied SetResult and alternative interpretations.

Limits: Rolling source design; no claim of complete effect-row enforcement or universal multi-shot stack capture.

## Source D139

[Nessos Eff Effect source](https://raw.githubusercontent.com/nessos/Eff/master/src/Eff/Effect.cs)

Inspected: Effect<TResult> awaiter, Handle and Run/GetResult protocol.

Limits: Rolling master source, not pinned release compatibility.

## Source D140

[PurityAnalyzer author repository](https://github.com/ymassad/PurityAnalyzer)

Inspected: IsPure diagnostics, mutable-state/effect-call checks and pure-code example.

Limits: Rolling Roslyn analyzer; source title is not a soundness guarantee.

## Source D141

[PurityAnalyzer creator account and limits](https://www.dotnetcurry.com/csharp/1464/pure-code-csharp)

Inspected: Yacoub Massad's 0.6-era rules, purity levels, compiled-method trust/configuration and false-positive/negative admission.

Limits: Primary creator explanation on publisher site; historical limits not asserted as exhaustive current defect list.

## Source D142

[SharpFocus author repository](https://github.com/trrahul/SharpFocus)

Inspected: Forward/backward program slicing, intra-method analysis and cross-method roadmap.

Limits: Visualization route, not established confidentiality/declassification enforcement.

## Source D143

[Microsoft attached/detached task contract](https://learn.microsoft.com/en-us/dotnet/standard/parallel-programming/attached-and-detached-child-tasks)

Inspected: Parent completion/exception propagation, detached defaults and Task.Run DenyChildAttach.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D144

[.NET 10 Task.WaitAsync](https://learn.microsoft.com/en-us/dotnet/api/system.threading.tasks.task.waitasync?view=net-10.0)

Inspected: Task/timeout/cancellation completion of a wait wrapper.

Limits: Does not itself cancel the original operation.

## Source D145

[Microsoft System.Threading.Channels guide](https://learn.microsoft.com/en-us/dotnet/core/extensions/channels)

Inspected: Shared-framework inclusion, typed producer/consumer APIs, bounded Wait versus Drop modes and completion.

Limits: Framework API applied to .NET 10; creator promises and mutable payload discipline remain.

## Source D146

[Microsoft managed threading guide](https://learn.microsoft.com/en-us/dotnet/standard/threading/threads-and-threading)

Inspected: Managed threads, concurrent task execution and synchronization requirements.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D147

[C# lock statement and runtime lowering](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/statements/lock)

Inspected: Monitor versus C# 13/.NET 9+ Lock lowering, reentrancy, exception-safe release and await exclusion.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D148

[Safe Concurrency for Aggregate Objects with Invariants (2005)](https://www.microsoft.com/en-us/research/wp-content/uploads/2005/01/SafeConcurrencySEFM2005.pdf)

Inspected: Sections4.1-5.2, physical pages7-8: ownership verification versus runtime checks, DRF model and Spec# prototype limits.

Limits: Primary paper text inspected; browser screenshots of selected pages failed cache fetch. No visual-layout verification or reproduction. Arrays/system-library specifications were future work in this prototype.

## Source D149

[language-ext v5-line STM API](https://louthy.github.io/language-ext/LanguageExt.Core/Concurrency/STM/)

Inspected: Ref<A> transactional mutation, sync, isolation, MVCC and commute's repeated application.

Limits: Rolling generated API; v5 spelling differs from older wiki atomic examples.

## Source D150

[language-ext author concurrency wiki](https://github.com/louthy/language-ext/wiki/Concurrency)

Inspected: Ref atomic multi-value updates, conflict retries and snapshot/serializable differences.

Limits: Older atomic examples inspected alongside current Ref/sync API; irreversible effects are not rolled back.

## Source D151

[Microsoft PLINQ introduction](https://learn.microsoft.com/en-us/dotnet/standard/parallel-programming/introduction-to-plinq)

Inspected: AsParallel, ordering, degree/cancellation controls, selective sequential execution and overhead.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D152

[Akka.NET actor-system contract](https://getakka.net/articles/concepts/actor-systems.html)

Inspected: Mailbox/state encapsulation, remote systems and mutable-message/state leakage warning.

Limits: Rolling provider1.x documentation; no current binary compatibility certification.

## Source D153

[Akka.NET delivery reliability](https://getakka.net/articles/concepts/message-delivery-reliability.html)

Inspected: Tell/Ask at-most-once, sender-receiver ordering and acknowledgment boundary.

Limits: Rolling provider documentation; no automatic exactly-once business effects.

## Source D154

[Akka.NET supervision and restart policy](https://getakka.net/articles/concepts/supervision.html)

Inspected: Parental supervision, restart instance/mailbox rules, one/all-for-one limits, escalation and backoff.

Limits: Rolling provider1.x documentation; restart is not failed-message replay or convergence proof.

## Source D155

[Temporal workflow execution and replay](https://docs.temporal.io/workflow-execution)

Inspected: Durable Event History, replay checking and recoverable worker/cache state.

Limits: Rolling provider contract, not arbitrary CLR state persistence.

## Source D156

[Temporal .NET SDK core README](https://github.com/temporalio/sdk-dotnet/blob/main/src/Temporalio/README.md)

Inspected: Workflow constraints/custom scheduler, exceptions/cancellation, Patched/DeprecatePatch and replay APIs.

Limits: Rolling main source: no pinned SDK/server version claim or automatic sandbox for C# nondeterminism.

## Source D157

[Temporal Workflow ID reuse/conflict policy](https://docs.temporal.io/workflow-execution/workflowid-runid)

Inspected: Active Namespace uniqueness, retained-history Reject Duplicate and conflict policy.

Limits: Identity enforcement is scoped to starts and retention, not all Activity effects.

## Source D158

[Akka.NET Event Adapters](https://getakka.net/articles/persistence/event-adapters.html)

Inspected: Version upcasts, ToJournal/FromJournal mapping and zero-to-many ordered adapted events.

Limits: Provider/configuration scope, not universal live-frame migration.

## Source D159

[Akka.NET persistence recovery](https://getakka.net/articles/persistence/event-sourcing.html)

Inspected: SnapshotOffer/event recovery, disabling incompatible snapshots, recovery failures and retained-event requirement.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D160

[language-ext v5-line author README](https://github.com/louthy/language-ext)

Inspected: Either/Fin, Eff<RT,A>, Monad<M>/higher-kinded traits and runtime capability abstractions.

Limits: Carrier abstraction does not statically enumerate all C# effects; wiki may predate v5.

## Source D161

[Microsoft Coyote research project](https://www.microsoft.com/en-us/research/project/coyote/)

Inspected: Systematic scheduling tests, safety/liveness bug finding and reproducibility.

Limits: Testing route is not a proof that all races are excluded.

## Source D162

[.NET 10 Monitor.Wait](https://learn.microsoft.com/en-us/dotnet/api/system.threading.monitor.wait?view=net-10.0)

Inspected: Release/reacquire monitor, Pulse/PulseAll wait queues and timeout versus lock reacquisition.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D163

[Visual Studio2022 T4 templates](https://learn.microsoft.com/en-us/visualstudio/modeling/code-generation-and-t4-text-templates?view=vs-2022)

Inspected: Design-time text/control/expression blocks generate source and other artifacts; runtime template distinction.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D164

[Roslyn incremental generator cookbook](https://github.com/dotnet/roslyn/blob/main/docs/features/incremental-generators.cookbook.md)

Inspected: Attribute-driven partial-method generation, AdditionalFiles transformation and incremental providers.

Limits: Rolling main-branch recipe; experimental pre-compilation phase is excluded from claims.

## Source D165

[LeMP author macro guide](https://ecsharp.net/lemp/)

Inspected: GenerateInRangeMethods substitution, quoted LNode metadata construction and generated output.

Limits: Inspected alternatives do not establish automatic binding hygiene.

## Source D166

[C# expression trees](https://learn.microsoft.com/en-us/dotnet/csharp/advanced-topics/expression-trees/)

Inspected: Expression<Func<int,bool>> construction, later execution and expression-lambda/async restrictions.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D167

[MSBuild Exec task](https://learn.microsoft.com/en-us/visualstudio/msbuild/exec-task?view=vs-2022)

Inspected: Timeout terminates task executable; default Int32.MaxValue means no timeout.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D168

[MSBuild security best practices](https://learn.microsoft.com/en-us/visualstudio/msbuild/msbuild-security-best-practices?view=vs-2022)

Inspected: Build/restore/evaluation and project imports can execute arbitrary code; trusted project boundary.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D169

[Docker BuildKit Dockerfile authority boundaries](https://docs.docker.com/reference/dockerfile/)

Inspected: RUN --network=none and default sandbox versus insecure entitlement.

Limits: Host isolation only; not a Roslyn/MSBuild per-generator permission contract.

## Source D170

[C# preprocessor directives](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/preprocessor-directives)

Inspected: Boolean #define/#if selection and DefineConstants; no assigned macro values.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D171

[Reflection in .NET](https://learn.microsoft.com/en-us/dotnet/fundamentals/reflection/overview)

Inspected: Type/Assembly/MemberInfo inspection; MetadataLoadContext and CustomAttributeData avoid attribute instantiation.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D172

[C# attributes specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/attributes)

Inspected: 23.2 attribute classes/usage, metadata attachment and reflection.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D173

[Roslyn scripting API samples](https://github.com/dotnet/roslyn/blob/main/docs/wiki/Scripting-API-Samples.md)

Inspected: CSharpScript.EvaluateAsync, compilation diagnostics, globals/references and reused compiled scripts.

Limits: Separately supplied first-party scripting package; not automatically a standard-library feature or sandbox.

## Source D174

[.NET10 ExpandoObject](https://learn.microsoft.com/en-us/dotnet/api/system.dynamic.expandoobject?view=net-10.0)

Inspected: Runtime addition/removal of dynamic properties, method delegates and events; dictionary view.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D175

[System.Text.Json source generation](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/source-generation)

Inspected: JsonSerializable context and JsonTypeInfo; runtime object-member types require explicit registrations.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D176

[.NET10 StackTrace](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.stacktrace?view=net-10.0)

Inspected: Current/exception frames, debug symbols and optimization-caused missing calls.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D177

[Roslyn syntax model recovery](https://learn.microsoft.com/en-us/dotnet/csharp/roslyn-sdk/work-with-syntax)

Inspected: Missing/skipped tokens preserve malformed source with IsMissing/empty spans.

Limits: Syntax recovery alone does not establish typed-hole context or execution.

## Source D178

[NuGet PackageReference and locking](https://learn.microsoft.com/en-us/nuget/consume-packages/package-references-in-project-files)

Inspected: Transitive restore, packages.lock.json/locked mode and downstream project lock limitations.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D179

[NuGet central package management](https://learn.microsoft.com/en-us/nuget/consume-packages/central-package-management)

Inspected: Directory.Packages.props shared versions; closest file imported by default.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D180

[.NET SDK dotnet build](https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-build)

Inspected: Project/solution build, implicit restore and --no-restore requiring existing assets.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D181

[C# deterministic code-generation options](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/compiler-options/code-generation)

Inspected: Deterministic default and documented compiler/input/environment list.

Limits: Deterministic compiler output does not itself make arbitrary build steps reproducible.

## Source D182

[NuGet signed-package trust configuration](https://learn.microsoft.com/en-us/nuget/consume-packages/installing-signed-packages)

Inspected: NuGet4.9+/VS15.9 Windows: signatureValidationMode=require and trusted author/repository fingerprints.

Limits: Windows-scoped documented route; certificate trust/rotation remain operator decisions.

## Source D183

[NuGet vulnerability auditing](https://learn.microsoft.com/en-us/nuget/concepts/auditing-packages)

Inspected: VulnerabilityInfo sources, severities/suppressions, net10 default all-dependency mode and unavailable-feed warnings.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D184

[.NET SDK dotnet format](https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-format)

Inspected: SDK6+: EditorConfig, verify-no-changes, implicit restore and untrusted-project warning.

Limits: No .NET11-only switches claimed.

## Source D185

[.NET SDK code analysis](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/overview)

Inspected: SDK-shipped CAxxxx analyzers, net5+ defaults, .NET10 enabled rules and configurable severity.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D186

[.NET SDK dotnet test](https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test)

Inspected: SDK10 VSTest default and global.json-selected MTP1.7+ runner; adapters/framework distinction.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D187

[SharpFuzz author README](https://github.com/Metalnem/sharpfuzz)

Inspected: AFL-based tool, separate installation, OutOfProcess.Run JSON-parser harness and crashing corpus.

Limits: Rolling author instructions; host/native engine setup separate from .NET language.

## Source D188

[Visual Studio2022 debugger](https://learn.microsoft.com/en-us/visualstudio/debugger/debugger-feature-tour?view=vs-2022)

Inspected: Breakpoints, variable inspection, run-to-cursor, stepping and restart.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D189

[dotnet-trace EventPipe diagnostics](https://learn.microsoft.com/en-us/dotnet/core/diagnostics/dotnet-trace)

Inspected: collect managed samples/GC events, profile/provider settings, attach limitations.

Limits: Rolling tool contract; sampled thread time is not on-CPU time. New collect-linux preview excluded.

## Source D190

[Microsoft C# VS Code extension](https://github.com/dotnet/vscode-csharp)

Inspected: LSP-backed Roslyn/Razor type information, navigation, completion and separate install dependency.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D191

[Roslyn4.13 Diagnostic API](https://learn.microsoft.com/en-us/dotnet/api/microsoft.codeanalysis.diagnostic?view=roslyn-dotnet-4.13.0)

Inspected: Diagnostic Id, primary Location/None, severity and suppression.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D192

[C# compiler diagnostic log options](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/compiler-options/errors-warnings)

Inspected: ErrorLog emits compiler/analyzer diagnostics as SARIF1 or2.1.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D193

[MSBuild2022 incremental builds](https://learn.microsoft.com/en-us/visualstudio/msbuild/incremental-builds?view=vs-2022)

Inspected: Inputs/Outputs timestamp matching, output inference and changed-list caveat.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D194

[Microsoft .NET Interactive FAQ](https://github.com/dotnet/interactive/blob/main/docs/FAQ.md)

Inspected: CSI C# REPL powered by Roslyn scripting, distinct from .NET Interactive.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D195

[SharpFuzz author implementation explanation](https://mijailovic.net/2019/01/03/sharpfuzz/)

Inspected: 2019-01-03 Technical details: IL branch instrumentation and coverage feedback to AFL through shared memory.

Limits: Historical mechanism explanation, paired with current author harness documentation; not current runtime certification.

## Source D196

[.NET 10 File](https://learn.microsoft.com/en-us/dotnet/api/system.io.file?view=net-10.0)

Inspected: Create/open/copy/move/delete and file access/share APIs.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D197

[.NET 10 Path.GetFullPath](https://learn.microsoft.com/en-us/dotnet/api/system.io.path.getfullpath?view=net-10.0)

Inspected: Base-path overload and non-existent paths.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D198

[.NET 10 EnumerationOptions](https://learn.microsoft.com/en-us/dotnet/api/system.io.enumerationoptions?view=net-10.0)

Inspected: RecurseSubdirectories, IgnoreInaccessible, AttributesToSkip and MaxRecursionDepth.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D199

[.NET 10 directory enumeration](https://learn.microsoft.com/en-us/dotnet/api/system.io.directory.getfiles?view=net-10.0)

Inspected: Unspecified result order, target case rules and access errors.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D200

[.NET 10 temporary files](https://learn.microsoft.com/en-us/dotnet/api/system.io.path.gettempfilename?view=net-10.0)

Inspected: Creation, collision failure and removed .NET 8 count restriction.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D201

[.NET 10 Unix creation mode](https://learn.microsoft.com/en-us/dotnet/api/system.io.filestreamoptions.unixcreatemode?view=net-10.0)

Inspected: Explicit Unix mode on newly created files; target-specific creation policy.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D202

[.NET 10 File.Move](https://learn.microsoft.com/en-us/dotnet/api/system.io.file.move?view=net-10.0)

Inspected: Overwrite overload and cross-volume copy/delete.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D203

[.NET 10 File.Replace](https://learn.microsoft.com/en-us/dotnet/api/system.io.file.replace?view=net-10.0)

Inspected: Source/destination replacement and backup; cross-volume limitation.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D204

[dotnet/runtime v10.0.0 Unix filesystem](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Private.CoreLib/src/System/IO/FileSystem.Unix.cs)

Inspected: Replace checks/backup steps and final rename; EXDEV Move fallback.

Limits: Pinned implementation, not a uniform language or multi-file crash-atomicity contract.

## Source D205

[Linux rename(2) author manual](https://man7.org/linux/man-pages/man2/rename.2.html)

Inspected: Atomic target-name replacement, open descriptors and filesystem limits.

Limits: Linux-specific host semantics; not Windows or every mounted filesystem certification.

## Source D206

[.NET 10 FileSystemWatcher](https://learn.microsoft.com/en-us/dotnet/api/system.io.filesystemwatcher?view=net-10.0)

Inspected: Buffer overflow, duplicates and moved-directory notifications.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D207

[.NET 10 BufferedStream](https://learn.microsoft.com/en-us/dotnet/api/system.io.bufferedstream?view=net-10.0)

Inspected: Buffered read/write, flush and closure of underlying stream.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D208

[.NET 10 Stream.Read](https://learn.microsoft.com/en-us/dotnet/api/system.io.stream.read?view=net-10.0)

Inspected: Short reads and zero/EOF.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D209

[.NET 10 subprocess output](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.standardoutput?view=net-10.0)

Inspected: Concrete redirect/read/wait examples and stdout/stderr deadlocks.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D210

[.NET 10 Process.WaitForExitAsync](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.waitforexitasync?view=net-10.0)

Inspected: Exit task and cancellation.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D211

[.NET 10 Process.Kill](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.kill?view=net-10.0)

Inspected: Whole-tree request, inaccessible descendants and partial failure.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D212

[System.CommandLine tutorial](https://learn.microsoft.com/en-us/dotnet/standard/commandline/get-started-tutorial)

Inspected: Current first-party external package: RootCommand, options, arguments, errors and subcommands.

Limits: Current documented package API for .NET 10 callers, not C# syntax or an automatically installed core API.

## Source D213

[.NET 10 Socket.Send](https://learn.microsoft.com/en-us/dotnet/api/system.net.sockets.socket.send?view=net-10.0)

Inspected: Blocking/nonblocking partial send, timeout and buffer-versus-delivery.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D214

[.NET 10 Socket.ReceiveMessageFrom](https://learn.microsoft.com/en-us/dotnet/api/system.net.sockets.socket.receivemessagefrom?view=net-10.0)

Inspected: Datagram buffer, endpoint, flags and packet information.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D215

[.NET 10 SocketFlags](https://learn.microsoft.com/en-us/dotnet/api/system.net.sockets.socketflags?view=net-10.0)

Inspected: Truncated and ControlDataTruncated.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D216

[.NET 10 cancellable DNS lookup](https://learn.microsoft.com/en-us/dotnet/api/system.net.dns.gethostaddressesasync?view=net-10.0)

Inspected: CancellationToken and AddressFamily overloads.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D217

[.NET 10 resolver host boundary](https://learn.microsoft.com/en-us/dotnet/api/system.net.dns.gethostaddresses?view=net-10.0)

Inspected: OS getaddrinfo, hosts file and OS IPv6 support.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D218

[.NET 10 Uri](https://learn.microsoft.com/en-us/dotnet/api/system.uri?view=net-10.0)

Inspected: Components, escaping and destination security considerations.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D219

[SslStream first-party best practices](https://learn.microsoft.com/en-us/dotnet/core/extensions/sslstream-best-practices)

Inspected: OS-selected protocol defaults, target cipher policy and certificate validation.

Limits: Apply .NET 10 scope; explicitly do not import later .NET 11 AIA behavior.

## Source D220

[.NET 10 TLS target hostname](https://learn.microsoft.com/en-us/dotnet/api/system.net.security.sslclientauthenticationoptions.targethost?view=net-10.0)

Inspected: Certificate hostname validation, SNI and empty-host callback obligation.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D221

[.NET 10 HttpClient](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient?view=net-10.0)

Inspected: Requests, responses, status, headers and content.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D222

[.NET 10 HTTP request version](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httprequestmessage.version?view=net-10.0)

Inspected: Default message version 1.1.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D223

[HttpClient lifetime guidance](https://learn.microsoft.com/en-us/dotnet/fundamentals/networking/http/httpclient-guidelines)

Inspected: Handler-owned pools, reuse, DNS renewal and pooled connection lifetime.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D224

[.NET 10 HTTP completion options](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpcompletionoption?view=net-10.0)

Inspected: Headers-only completion, timeout/buffer limit boundary and explicit body cancellation sample.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D225

[.NET 10 HttpClient.Timeout](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.timeout?view=net-10.0)

Inspected: 100-second default and infinite option.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D226

[.NET 10 HTTP connect timeout](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.socketshttphandler.connecttimeout?view=net-10.0)

Inspected: Infinite default and explicit connect interval.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D227

[.NET 10 redirect handler policy](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclienthandler.allowautoredirect?view=net-10.0)

Inspected: Authorization clearing, retained custom headers/raw cookies and cookie container.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D228

[dotnet/runtime v10.0.0 redirects](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Net.Http/src/System/Net/Http/SocketsHttpHandler/RedirectHandler.cs)

Inspected: POST and 303 method conversion, authorization removal and HTTPS downgrade rejection.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D229

[.NET 10 CookieContainer](https://learn.microsoft.com/en-us/dotnet/api/system.net.cookiecontainer?view=net-10.0)

Inspected: Domain-aware jar, capacities and eviction.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D230

[ASP.NET Core 10 Kestrel limits](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/servers/kestrel/options?view=aspnetcore-10.0)

Inspected: Request body, connection and timeout options.

Limits: First-party ASP.NET Core shared-framework deployment; not the C# language or core-only runtime.

## Source D231

[ASP.NET Core 10 minimal routes](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis?view=aspnetcore-10.0)

Inspected: MapGet, handler responses and explicit middleware.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D232

[.NET 10 ClientWebSocket](https://learn.microsoft.com/en-us/dotnet/api/system.net.websockets.clientwebsocket?view=net-10.0)

Inspected: Client operations and exactly one concurrent send/receive.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D233

[ASP.NET Core 10 WebSockets](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/websockets?view=aspnetcore-10.0)

Inspected: Middleware, allowed origins, framing and keepalive configuration.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D234

[System.Text.Json invalid JSON policy](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/invalid-json)

Inspected: Comments/trailing-comma opt-ins and quoted-number/web defaults.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D235

[.NET 10 JsonElement.TryGetInt64](https://learn.microsoft.com/en-us/dotnet/api/system.text.json.jsonelement.trygetint64?view=net-10.0)

Inspected: Representability result and wrong-kind/disposed exceptions.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D236

[System.Text.Json required members](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/required-properties)

Inspected: Missing required fields and constructor-parameter options.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D237

[.NET 10 ZIP extraction](https://learn.microsoft.com/en-us/dotnet/api/system.io.compression.zipfile.extracttodirectory?view=net-10.0)

Inspected: Lexical containment, existing symlinks, partial failure and absent extraction-size/count cap.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D238

[.NET 10 GZipStream](https://learn.microsoft.com/en-us/dotnet/api/system.io.compression.gzipstream?view=net-10.0)

Inspected: Streaming gzip/DEFLATE and CRC corruption detection.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D239

[.NET 10 XML DTD processing](https://learn.microsoft.com/en-us/dotnet/api/system.xml.xmlreadersettings.dtdprocessing?view=net-10.0)

Inspected: Prohibit default and parse/ignore modes.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D240

[.NET 10 XML resolver](https://learn.microsoft.com/en-us/dotnet/api/system.xml.xmlreadersettings.xmlresolver?view=net-10.0)

Inspected: Null resolver prevents external resource access.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D241

[.NET 10 XML document budget](https://learn.microsoft.com/en-us/dotnet/api/system.xml.xmlreadersettings.maxcharactersindocument?view=net-10.0)

Inspected: Zero unlimited default, expansion counted and XmlException on limit.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D242

[CsvHelper getting started](https://joshclose.github.io/CsvHelper/getting-started/)

Inspected: Culture-dependent delimiter, CRLF writing, quote/reading and deferred records.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D243

[CsvHelper 33.1.0 defaults](https://raw.githubusercontent.com/JoshClose/CsvHelper/33.1.0/src/CsvHelper/Configuration/ConfigurationFunctions.cs)

Inspected: BadDataFound/MissingFieldFound exceptions and ShouldQuote.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D244

[Tomlyn 0.19.0 author README](https://raw.githubusercontent.com/xoofx/Tomlyn/0.19.0/readme.md)

Inspected: TOML 1.0, ToModel/FromModel, syntax diagnostics and member-name mapping.

Limits: Pinned older package, not current v1 API or its TOML 1.1 behavior.

## Source D245

[.NET 10 DbConnection](https://learn.microsoft.com/en-us/dotnet/api/system.data.common.dbconnection?view=net-10.0)

Inspected: Provider-neutral abstract connection, command and transaction interface.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D246

[Microsoft.Data.Sqlite overview](https://learn.microsoft.com/en-us/dotnet/standard/data/sqlite/)

Inspected: External first-party ADO.NET provider and parameterized reader example.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D247

[Microsoft.Data.Sqlite engine deployment](https://learn.microsoft.com/en-us/dotnet/standard/data/sqlite/custom-versions)

Inspected: SQLitePCLRaw default native bundle and alternative Core/provider selection.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D248

[Microsoft.Data.Sqlite transactions](https://learn.microsoft.com/en-us/dotnet/standard/data/sqlite/transactions)

Inspected: Single writer, timeout, isolation promotion and rollback example.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D249

[Microsoft.Data.Sqlite async limitations](https://learn.microsoft.com/en-us/dotnet/standard/data/sqlite/async)

Inspected: SQLite has no async I/O; ADO.NET async methods execute synchronously.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D250

[Microsoft.Extensions.Configuration](https://learn.microsoft.com/en-us/dotnet/core/extensions/configuration)

Inspected: net10 example with 10.0.12 packages; providers, loading and binding.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D251

[Microsoft.Extensions.Options validation](https://learn.microsoft.com/en-us/dotnet/core/extensions/options)

Inspected: Bind, DataAnnotations/custom Validate and ValidateOnStart.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D252

[Microsoft.Extensions.Logging overview](https://learn.microsoft.com/en-us/dotnet/core/extensions/logging/overview)

Inspected: Structured ILogger messages, providers and separate console package installation.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D253

[.NET 10 Meter](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.metrics.meter?view=net-10.0)

Inspected: Counter, Gauge, Histogram and observable instruments.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D254

[.NET metrics instrumentation](https://learn.microsoft.com/en-us/dotnet/core/diagnostics/metrics-instrumentation)

Inspected: Tags, measurements, aggregation/collector interaction and cardinality.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D255

[.NET 10 TimeProvider.System](https://learn.microsoft.com/en-us/dotnet/api/system.timeprovider.system?view=net-10.0)

Inspected: UTC wall time, local zone, Stopwatch timestamp and Timer backing.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D256

[dotnet/runtime v10.0.0 Stopwatch Unix](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Private.CoreLib/src/System/Diagnostics/Stopwatch.Unix.cs)

Inspected: Timestamp routes to Interop.Sys.GetTimestamp.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D257

[dotnet/runtime v10.0.0 clock bridge](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/native/libs/System.Native/pal_time.c)

Inspected: SystemNative_GetTimestamp calls minipal_hires_ticks.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D258

[dotnet/runtime v10.0.0 native elapsed clock](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/native/minipal/time.c)

Inspected: Windows QPC; Unix CLOCK_UPTIME_RAW or CLOCK_MONOTONIC.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D259

[.NET 10 TimeZoneInfo conversion](https://learn.microsoft.com/en-us/dotnet/api/system.timezoneinfo.converttime?view=net-10.0)

Inspected: Ambiguous standard time, invalid time exception and DateTimeOffset scope.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D260

[.NET 10 zone data sources](https://learn.microsoft.com/en-us/dotnet/api/system.timezoneinfo.findsystemtimezonebyid?view=net-10.0)

Inspected: Windows registry/IANA conditions and ICU targets.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D261

[.NET 10 Random](https://learn.microsoft.com/en-us/dotnet/api/system.random?view=net-10.0)

Inspected: Seeded pseudorandom generator versus cryptographic sources.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D262

[.NET cross-platform cryptography](https://learn.microsoft.com/en-us/dotnet/standard/security/cross-platform-cryptography)

Inspected: Native-provider and algorithm differences across Windows, OpenSSL, Apple and browser targets.

Limits: Current guide selected .NET 10-relevant common algorithms; not later-framework certification or universal availability.

## Source D263

[.NET 10 cryptographic random fill](https://learn.microsoft.com/en-us/dotnet/api/system.security.cryptography.randomnumbergenerator.fill?view=net-10.0)

Inspected: Cryptographically strong byte span fill.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D264

[dotnet/runtime v10.0.0 OpenSSL random failure](https://raw.githubusercontent.com/dotnet/runtime/v10.0.0/src/libraries/System.Security.Cryptography/src/System/Security/Cryptography/RandomNumberGeneratorImplementation.OpenSsl.cs)

Inspected: OpenSSL GetRandomBytes failure throws a cryptographic exception.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D265

[.NET 10 SHA256.HashData](https://learn.microsoft.com/en-us/dotnet/api/system.security.cryptography.sha256.hashdata?view=net-10.0)

Inspected: Byte, span and stream digest entry points.

Limits: Selected .NET 10 primary contract, inspected 2026-10-03; no execution or target qualification.

## Source D266

[.NET 10 Socket](https://learn.microsoft.com/en-us/dotnet/api/system.net.sockets.socket?view=net-10.0)

Inspected: TCP bind/listen/accept/connect, UDP and partial-transfer examples.

Limits: Selected primary contract; no runtime execution.

## Source D267

[.NET 10 Stream.Write](https://learn.microsoft.com/en-us/dotnet/api/system.io.stream.write?view=net-10.0)

Inspected: Write contract and I/O failure without partial-count result.

Limits: Selected primary contract; no runtime execution.

## Source D268

[.NET 10 ZipArchive](https://learn.microsoft.com/en-us/dotnet/api/system.io.compression.ziparchive?view=net-10.0)

Inspected: Archive read/create/update modes and entry streams.

Limits: Selected primary contract; no runtime execution.

## Source D269

[.NET 10 WebSocket message end](https://learn.microsoft.com/en-us/dotnet/api/system.net.websockets.websocketreceiveresult.endofmessage?view=net-10.0)

Inspected: EndOfMessage indicates completed versus fragmented message.

Limits: Selected primary contract; no runtime execution.

## Source D270

[.NET 10 HTTP pool idle timeout](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.socketshttphandler.pooledconnectionidletimeout?view=net-10.0)

Inspected: One-minute idle default in .NET 6+.

Limits: Selected primary contract, no runtime execution.

## Source D271

[.NET 10 HTTP connection concurrency](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.socketshttphandler.maxconnectionsperserver?view=net-10.0)

Inspected: Per-server simultaneous TCP limit and server identity.

Limits: Selected primary contract, no runtime execution.

## Source D272

[.NET 10 Socket receive timeout](https://learn.microsoft.com/en-us/dotnet/api/system.net.sockets.socket.receivetimeout?view=net-10.0)

Inspected: Synchronous-only timeout, zero/-1 infinite default, SocketException.

Limits: Selected primary contract, no runtime execution.

## Source D273

[.NET managed execution](https://learn.microsoft.com/en-us/dotnet/standard/managed-execution-process)

Inspected: C# compiler emits CIL/metadata; CLR JIT translates managed methods; not every .NET deployment is JIT.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D274

[.NET Native AOT cross-compilation](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/cross-compile)

Inspected: No direct cross-OS support; x64/Arm64 same-OS cross architecture with native SDK/linker.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D275

[.NET Native AOT shared libraries](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/libraries)

Inspected: Self-contained shared library, UnmanagedCallersOnly EntryPoint exports; static libraries/unloading unsupported.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D276

[.NET10 UnmanagedCallersOnly](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.interopservices.unmanagedcallersonlyattribute?view=net-10.0)

Inspected: Static/non-generic/blittable restrictions, EntryPoint and explicit/default platform calling convention.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D277

[.NET native hosting construction](https://learn.microsoft.com/en-us/dotnet/core/tutorials/netcore-hosting)

Inspected: nethost/hostfxr initialization, managed delegate and close; framework-dependent deployment restriction.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D278

[Blazor .NET10 WebAssembly interpreter/AOT](https://learn.microsoft.com/en-us/aspnet/core/blazor/webassembly-build-tools-and-aot?view=aspnetcore-10.0)

Inspected: IL interpreter plus partial Jiterpreter; RunAOTCompilation publish; SDK-specific wasm-tools/Emscripten workload.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D279

[ILGPU kernel restrictions](https://ilgpu.net/docs/03-advanced/02-kernels/)

Inspected: Static value-type kernels, buffer/view ownership, no recursion/reference types/boxing/exception handling.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D280

[ILGPU provider setup](https://ilgpu.net/docs/01-primers/01-setting-up-ilgpu/)

Inspected: 1.0.0 tutorial scope, separate ILGPU package and OpenCL/PTX GPU backends.

Limits: Rolling advanced guide and explicitly 1.0.0 setup tutorial; no current .NET10 compatibility claim from that old example.

## Source D281

[Roslyn SymbolKey implementation](https://raw.githubusercontent.com/dotnet/roslyn/main/src/Workspaces/SharedUtilitiesAndExtensions/Compiler/Core/SymbolKey/SymbolKey.cs)

Inspected: Internal SymbolKey recursive identity, ambiguity, version7 serialization check and cache-only persistence.

Limits: Rolling main internal implementation, not promised public API or cross-version/rename-stable identity.

## Source D282

[Roslyn checked syntax transformation construction](https://learn.microsoft.com/en-us/dotnet/csharp/roslyn-sdk/get-started/syntax-transformation)

Inspected: Immutable trees; concrete type-to-var rewrite uses SemanticModel and SymbolEqualityComparer before replacement.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D283

[Roslyn workspace admission implementation](https://raw.githubusercontent.com/dotnet/roslyn/main/src/Workspaces/Core/Portable/Workspace/Workspace.cs)

Inspected: TryApplyChanges rejects foreign/stale solution content versions and unsupported changes before host application; sequential host callbacks.

Limits: Rolling main inspection; stale admission does not imply disk-atomic commit or behavioral validation.

## Source D284

[Serena author README](https://github.com/oraios/serena)

Inspected: Java/C# language-server support, MCP stdio/HTTP clients and model/tool separation; marketing testimonials not evaluation evidence.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D285

[Serena symbol tools](https://raw.githubusercontent.com/oraios/serena/main/src/serena/tools/symbol_tools.py)

Inspected: FindSymbol/GetSymbolsOverview path/depth/body/match/character controls; overload indices; tool delegation.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D286

[Serena LSP API implementation](https://raw.githubusercontent.com/oraios/serena/main/src/serena/repl/api/lsp_api.py)

Inspected: find_symbol match overflow errors, collection rendering, restart_language_server and bounded query selectors.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D287

[Serena text output limits](https://raw.githubusercontent.com/oraios/serena/main/src/serena/util/text_utils.py)

Inspected: TextOutputUtils.limit_length rejects nonpositive caps, emits explicit overlength notice and optionally shorter representation.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D288

[Serena tool dispatch and recovery boundary](https://raw.githubusercontent.com/oraios/serena/main/src/serena/tools/tools_base.py)

Inspected: Terminated language-server restart/retry, cache-save failure logging and disabled per-edit diagnostics; not tested fault convergence.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D289

[VS Code workspace edit API](https://code.visualstudio.com/api/references/vscode-api)

Inspected: workspace.applyEdit text-only all-or-nothing versus resource-edit abort; public API is editor state, not durable transaction.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D290

[VS Code bulk text edit implementation](https://raw.githubusercontent.com/microsoft/vscode/main/src/vs/workbench/contrib/bulkEdit/browser/bulkTextEdits.ts)

Inspected: ModelEditTask expected version validation; all tasks checked before synchronous text application and grouped undo.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D291

[LSP3.17 workspace edit failure modes](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/workspaceEdit.md)

Inspected: Negotiated transactional/textOnlyTransactional/abort/undo distinctions; not a universal client guarantee.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D292

[LSP3.17 versioned document edits](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/textDocumentEdit.md)

Inspected: Document-state S_i to S_i+1 edits with OptionalVersionedTextDocumentIdentifier; no overlapping edits.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D293

[VS Code agent approval policy](https://code.visualstudio.com/docs/agents/run/approvals)

Inspected: Manual versus Allow all; tool/URL approval versus independent sandbox; terminal auto-approval is not a security boundary.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D294

[GitHub Actions .NET construction](https://docs.github.com/en/actions/tutorials/build-and-test-code/net)

Inspected: Push/PR workflow with setup-dotnet, restore/build/test and uploaded test results.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D295

[GitHub Actions rerun contract](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs)

Inspected: Same commit/ref and original privileges; rerun permission/time/count limits.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D296

[SWE-Sharp-Bench v1 study](https://arxiv.org/html/2511.02352v1)

Inspected: 150 C# tasks, pass/fail/pass filtering, model-agent resolution rates, single attempt and two-hour timeout; no measured cost table found in inspected text.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D297

[SWE-Sharp-Bench author artifacts](https://github.com/microsoft/prose/tree/main/misc/SWE-Sharp-Bench)

Inspected: Dated model-agent correctness leaderboard, run-log/trajectory layout and metadata requirements.

Limits: Inspected README, not every per-run trajectory; measured aggregate task cost not established.

## Source D298

[What is new in C# 14](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-14)

Inspected: C# 14 on .NET 10: extension blocks, field keyword, null-conditional assignment, implicit span conversions, partial constructors/events, user compound assignment, lambda parameter modifiers, nameof unbound generics.

Limits: Feature summary page; detailed rules are in feature specifications.

## Source D299

[What is new in C# 15 (preview)](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-15)

Inspected: Updated 2026-09-14: union types with implicit case conversions and exhaustive switch checking (UnionAttribute/IUnion from .NET 11 Preview 5; some specification features not yet implemented), closed modifier restricting derivation to the declaring assembly for exhaustiveness, collection-expression with(...) arguments, extension indexers, labeled break/continue, memory-safety changes.

Limits: Preview language version; not released support on 2026-10-12.
