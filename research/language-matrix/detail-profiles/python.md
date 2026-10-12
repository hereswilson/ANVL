# Python detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/python.md) · [Detail owner](../details/python.json)

Reviewed: 2026-10-12 UTC. Scope: Python 3.14.8 reference/stdlib; CPython 3.14 implementation details, mypy 2.4.0, NumPy 2.5, more-itertools 11.1.0, Pyrsistent v0.20.0 and regex 2026.9.29 are separately scoped and not runtime-qualified. 2026-10-12 check: Python 3.15.0 released 2026-10-09 (D60); 3.15 What is New, execution model, functools and abc pages inspected as D59-D63 (some 3.15 pages still displayed rc headers); existing claims remain scoped to 3.14.8 documentation unless noted. No interpreter executed.

Explicit subfeature review, not broad-row inheritance. The 2026-10-03 pilot's twelve F01/F02 claims are preserved; checkpoint 003 freshly reviews the other sixteen F01/F02 plus all forty F03/F04 questions. Intrusive ownership/lifetime remains an investigated unknown, alongside the pilot's loop-contract unknown. Documentation is not execution or whole-language completion. Checkpoint 004 freshly reviews all thirty F05/F06 questions, including seven inherited cells; saturation and exposed SIMD lanes remain investigated unknowns, and locale collation is host/data-version partial. 2026-10-12 check: rechecked all priority-family claims plus absent/unknown and version statements against Python 3.15 release material; corrected F12.interfaces (tooling to standard_library, split from its Protocol group, D63); added 3.15 notes to F04.ordered_map and F05.encoding_conversion; filled 30 previously missing priority questions (16 with support, 14 investigated unknowns) from D59-D63 and existing sources. Several targeted pages (typing spec/docs, exceptions, mypy, Hypothesis, PEP 695) were rate-limited and are listed as gaps. No execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | Assignment rebinds a local name; it does not copy or mutate the previously referenced object. | [D1](#source-d1), [D20](#source-d20) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | tooling | typing.Final directs static checkers to reject reassignment. Runtime rebinding and mutation through the referent remain possible; this is not deep immutability. | [D17](#source-d17), [D18](#source-d18) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Nested scopes use the nearest binding; an inner binding can hide an outer one. global/nonlocal select other scopes; function-local binding is determined across the block. | [D1](#source-d1) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | absent | For ordinary identifiers, Python 3.14 section 4.2.2 resolves enclosing lexical scopes, globals and builtins, not arbitrary caller locals. The eval/exec namespace exceptions in 4.2.6 are explicit evaluation environments. ContextVar.get reads context-local values by ContextVar object; its debug name does not add dynamically scoped identifier lookup. | [D1](#source-d1), [D13](#source-d13) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Nested scopes use the nearest binding; an inner binding can hide an outer one. global/nonlocal select other scopes; function-local binding is determined across the block. | [D1](#source-d1) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | partial | Reading an unbound local raises UnboundLocalError at runtime, including branch-dependent initialization. The language rule is not a mandatory static definite-assignment proof. | [D1](#source-d1) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | tooling | PEP 591 allows literal-initialized Final names in checker-required literal contexts. This is a static constant convention, not runtime-enforced constants or a general constant-expression evaluator. | [D18](#source-d18), [D17](#source-d17) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if/elif/else select statement suites; x if condition else y evaluates only the selected result expression. | [S2](../profiles/python.md#source-s2), [D10](#source-d10) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | Section 6.11 guarantees and/or skip the right operand when the left determines the result; they return an operand, not necessarily bool. Truth testing itself can invoke user code. | [D10](#source-d10) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | def binds a callable with parameters; direct calls execute its body and return a value, or None without an explicit result. | [S2](../profiles/python.md#source-s2), [D4](#source-d4) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | return leaves the current call early; intervening finally suites run first. Generator return signals exhaustion instead. | [D4](#source-d4) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Named calls permit self/mutual recursion once names are bound. Interpreter recursion depth is limited; raising the platform-dependent limit excessively risks a crash. | [S2](../profiles/python.md#source-s2), [D1](#source-d1), [D5](#source-d5) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | Section 6.12 := binds an identifier and yields the assigned value. The target is not an attribute or subscript; several expression contexts require parentheses. | [D10](#source-d10) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | Section 6.16 specifies left-to-right expression evaluation and assignment RHS before targets. Section 6.3.3 evaluates arguments before calling; * unpacking is processed before keywords even when written later. Precedence and skipped short-circuit branches are separate rules. | [D10](#source-d10) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while checks its condition before each iteration and can execute zero times. | [S2](../profiles/python.md#source-s2) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | constructible | PEP 315's Notice documents while True with code before an inner if-not-condition/break as the do-while alternative; current section 8.2 grammar has no do clause. In this construction, continue before that test skips it and starts the next while cycle; rejected PEP continue semantics do not apply. | [D15](#source-d15), [S2](../profiles/python.md#source-s2), [D4](#source-d4) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | standard_library | range(start, stop, step) excludes stop in either direction; step zero raises ValueError. Ordinary for traverses this immutable integer sequence. | [D16](#source-d16), [S2](../profiles/python.md#source-s2) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for obtains an iterator from its iterable and assigns successive items to its target. | [S2](../profiles/python.md#source-s2) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | constructible | Tutorial 4.6 explicitly demonstrates while True with pass as unconditional repetition. This uses ordinary while syntax, not a dedicated loop keyword; interruption or an explicit transfer can still terminate it. | [D11](#source-d11), [S2](../profiles/python.md#source-s2) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | break exits the nearest enclosing loop, skipping its else suite; finally cleanup can intervene. | [D4](#source-d4), [S2](../profiles/python.md#source-s2) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | continue advances the nearest loop to its next cycle; for fetches the next item, while retests its condition. | [D4](#source-d4), [S2](../profiles/python.md#source-s2) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | absent | Sections 7.9-7.10 give break/continue no label operand and target only the nearest enclosing loop. This is absence of a named outer-loop exit construct, not inability to propagate exceptions or return from a function. | [D4](#source-d4) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | Section 7.9 break grammar has no value operand; sections 8.2-8.3 define statement loops, not loop expressions. return produces a function result, not a value from the loop's exit construct. | [D4](#source-d4), [S2](../profiles/python.md#source-s2) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | absent | CPython 3.14 What's New explicitly says Python-function tail-call optimization is not implemented. The optional tail-call interpreter concerns internal C opcode handlers and supplies no bounded-stack Python tail-call guarantee; other implementations are not surveyed. | [D12](#source-d12) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | Indented suites permit nested loops; tutorial 4.4 demonstrates separate n/x targets and innermost break. Targets bind in the surrounding code block, not fresh per-loop lexical scopes, so reusing one name overwrites that binding. | [S2](../profiles/python.md#source-s2), [D11](#source-d11), [D1](#source-d1) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | language | Loop else runs on exhaustion or a false while condition, but not on break; return/exception are not normal completion. | [S2](../profiles/python.md#source-s2) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | Investigated sections 8.2-8.3 loop grammar and 7.3 assert plus official-doc searches for loop invariant. No loop-specific contract clauses were found in that grammar; debug assertions do not establish checked preservation/progress and can be omitted under -O. No current verifier or documented invariant/variant construction was inspected. Do not infer proof support or ecosystem absence; next inspect a named Python-3.14-compatible verifier and its soundness/termination limits. | [S2](../profiles/python.md#source-s2), [D4](#source-d4) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | The Design FAQ explicitly excludes goto; chapter 7 simple_stmt and chapter 8 compound_stmt grammar provide no label-jump form. The FAQ's exception/handler construction is structured transfer and cannot jump into a loop, not an unrestricted goto facility. | [D14](#source-d14), [D4](#source-d4), [S2](../profiles/python.md#source-s2) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | standard_library | dataclasses generate named-field products and constructors from annotations. Field types are not generally runtime-validated; frozen only emulates restricted assignment. | [D19](#source-d19) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Tuples provide heterogeneous positional products; immutable slots can still reference mutable objects. | [S1](../profiles/python.md#source-s1), [D16](#source-d16) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | partial | PEP 636 demonstrates distinct class alternatives with different fields. Annotations describe payload types, but this is not a sealed, runtime-checked algebraic sum. | [D22](#source-d22), [D19](#source-d19), [D17](#source-d17) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | standard_library | enum.Enum declares finite named members; equal values can create aliases unless uniqueness is checked. These are library-created objects, not dedicated enum syntax. | [D21](#source-d21) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Assignment unpacks iterable products, including a starred remainder; class/sequence match patterns bind components on success. | [D4](#source-d4), [S2](../profiles/python.md#source-s2) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Since 3.10, match/case selects by structure. Failed-pattern bindings are intentionally unspecified, and unmatched subjects can fall through. | [S2](../profiles/python.md#source-s2) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | tooling | mypy 2.4 documentation supplies opt-in exhaustive-match diagnostics; assert_never also exposes unhandled statically typed alternatives. Python execution itself need not reject missing arms. | [D30](#source-d30), [D17](#source-d17), [S2](../profiles/python.md#source-s2) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | A guard runs after successful binding; false tries another case, exceptions propagate, and effects are permitted. | [S2](../profiles/python.md#source-s2) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | PEP 673's LinkedList example stores references to its own family; annotations/Self describe recursive relationships without enforcing them at runtime. | [D23](#source-d23) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | standard_library | copy.replace (3.13+) reconstructs supported records; dataclasses.replace calls initialization/post-initialization and restricts init=False fields. Unchanged mutable referents are not automatically deep-copied. | [D20](#source-d20), [D19](#source-d19) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | OR alternatives are tried left-to-right and must bind identical name sets. | [S2](../profiles/python.md#source-s2) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | language | Class-pattern attribute lookup can invoke computed properties/descriptors: a documented composition yielding a view, not arbitrary active-pattern function syntax. AttributeError fails that match; other getter errors escape. Do not assume getter evaluation counts. | [S2](../profiles/python.md#source-s2), [S1](../profiles/python.md#source-s1) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | ctypes T * N creates a homogeneous indexed array type of fixed extent. This low-level C-compatible representation is not an ordinary growable list. | [D24](#source-d24) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | language | CPython lists use resizable contiguous arrays of object references with spare capacity; no fixed growth factor is promised. Traversal follows indices under mutation, not stable element positions. | [D25](#source-d25), [D16](#source-d16) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | memoryview subviews share exported storage; list slices copy references. Releasing a view invalidates its use; a readonly view does not freeze a mutable exporter. | [D16](#source-d16), [D20](#source-d20) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | standard_library | memoryview exposes ndim/shape/strides and tuple indexing. cast can reshape compatible contiguous buffers without copying; native formats and unchanged byte length restrict it. | [D16](#source-d16) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | constructible | PEP 673 gives an explicit LinkedList node with value and next: LinkedList \| None, plus linked instances. This is a documented reference-chain construction, not Python list storage. | [D23](#source-d23) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | CPython 3.14 deque uses doubly linked fixed-size blocks and supplies forward/reverse traversal. It is not one heap node per element or a public node-handle API. | [D26](#source-d26), [D2](#source-d2) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | Inspected ctypes embedded next-pointer cells and keepalive metadata, plus CPython deque blocks. Neither establishes a complete user-element intrusive container ownership/unlink/lifetime contract here. Broad search produced no qualifying primary contract; no absence inferred. Next inspect a named adapter's ownership and removal guarantees for an actual consumer. | [D24](#source-d24), [D26](#source-d26) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | third_party | Pyrsistent v0.20.0 PVector updates retain old versions; its evolver documentation describes shared structure. Pure-Python/C-extension providers differ, and nested mutable values are not automatically frozen. Python 3.14 compatibility was not executed. | [D34](#source-d34) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | language | CPython dict is documented as a resizable hash table. Keys require consistent hashing/equality; portable mapping semantics do not fix collision costs or table layout. | [D25](#source-d25), [S1](../profiles/python.md#source-s1), [D16](#source-d16) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | language | dict guarantees insertion order since 3.7, not sorted order; updating preserves position, deleting/reinserting moves the key last. 2026-10-12: Python 3.15 adds built-in frozendict, which keeps insertion order but compares and hashes order-insensitively (hashable only when keys and values are). | [D16](#source-d16), [D59](#source-d59) |
| [F04.set](../detail-features/f04.md#f04set) Sets | language | set/frozenset store unique hashable objects under equality/hashing, not insertion order; immutable membership does not imply deep immutability. | [D16](#source-d16), [S1](../profiles/python.md#source-s1) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | collections.deque appends/pops at either end; empty pops fail. maxlen evicts from the opposite end on append; middle indexing is linear. | [D2](#source-d2) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | heapq maintains a list-backed min-heap using <; heappop removes the minimum and raises IndexError when empty. Max-heap APIs arrived in 3.14; arbitrary payloads may need explicit tie keys. | [D27](#source-d27) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | language | Built-in sequence indexing normalizes negatives then raises IndexError outside bounds; slicing clamps. ctypes pointer arithmetic is an unsafe alternative with no equivalent bounds guarantee. | [D16](#source-d16), [D24](#source-d24) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | partial | Mutable-sequence iterators continue by index; dict view mutation may raise RuntimeError or omit entries. Exported memoryviews can block resizing. These are type-specific contracts, not universal fail-fast traversal. | [D16](#source-d16) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | language | Sequence repetition reuses references, not element copies. A comprehension evaluates its element expression per iteration when fresh objects are needed. | [D16](#source-d16) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | list.sort reorders storage; auxiliary allocation is not zero-guaranteed and comparison failure can leave partial reordering. Inspecting/mutating the list during CPython sort is undefined. | [D16](#source-d16), [D6](#source-d6) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | sorted allocates a result list without reordering its input container; element referents remain shared. User key/comparison effects are not isolated. | [D6](#source-d6), [D20](#source-d20) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | list.sort and sorted preserve input order among equal keys, including reverse=True. | [D6](#source-d6) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | third_party | NumPy 2.5 numpy.sort(kind='heapsort') permits tie reordering; its table gives O(n log n) worst case and zero algorithm workspace. The sorted result and possible contiguous temporary still allocate; dtype/axis scope matters. | [D31](#source-d31) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | list.sort/sorted compute a key once per input record on a successful sort; a raising key can abort extraction. | [D6](#source-d6), [D16](#source-d16) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | functools.cmp_to_key adapts caller comparisons to sorting's < protocol. It does not repair incoherent ordering; mixed incomparable types can fail and NaNs remain unordered unless the caller defines a policy. | [D6](#source-d6), [D16](#source-d16) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | Sequence index(value) finds the first equal item and raises ValueError if absent; optional bounds restrict the search. Equality may execute user code. | [D16](#source-d16), [S1](../profiles/python.md#source-s1) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | constructible | The bisect documentation's index recipe combines bisect_left with bounds/equality checks: leftmost equal index or ValueError. Logarithmic bisection requires sorted, consistently ordered random-access input; it is not the bare insertion-boundary API. | [D7](#source-d7) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | standard_library | bisect_left/right bracket equal values without proving presence; key is applied to stored elements, not the search value. Search is logarithmic, insertion linear; shared-sequence concurrent use is unsupported. | [D7](#source-d7) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | third_party | more-itertools 11.1.0 partition returns stable false/true iterators, not an in-place split. Its inspected implementation shares one iterator and two deques: lagging output retains queued references; no fixed memory bound follows. | [D32](#source-d32), [D33](#source-d33) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | standard_library | heapq.nsmallest/nlargest return ordered top-k results. In CPython 3.14's heap branch, source analysis gives O(n log k) work and O(k) retained candidates; k=1 uses min/max, and k>=known input length sorts fully. No in-place nth API is implied. | [D27](#source-d27), [D28](#source-d28) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | constructible | Official itertools recipes distinguish unique_justseen (adjacent runs) from unique_everseen (global first occurrence). Global uniqueness retains seen hashable values/keys; these are recipes, not itertools built-ins or in-place compaction. | [D29](#source-d29) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | language | bytes is immutable binary storage; bytearray is mutable. Elements are integers 0..255, distinct from str; encoding is an explicit conversion, not an inherent property of bytes. | [D16](#source-d16) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | language | str stores Unicode code points, not a promised UTF-8 byte representation or normalized text. Surrogate code points can occur; strict UTF encoders reject them while surrogatepass deliberately permits them. Thus str alone is not a scalar-validity guarantee. | [D16](#source-d16), [D36](#source-d36) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | partial | Iteration and ord expose code points rather than UTF-16 units. Surrogates U+D800..U+DFFF remain possible, so scalar-only traversal requires a separately enforced input invariant; iteration neither segments graphemes nor normalizes. | [D16](#source-d16), [D36](#source-d36), [D55](#source-d55) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | third_party | Matthew Barnett's separately installed regex 2026.9.29 documents \X grapheme matching conforming to UAX #29 and Unicode 18.0.0. Its CPython target and non-ASCII PyPy warning are explicit. This provider's Unicode data differs from Python 3.14 unicodedata's 16.0.0; no conformance suite or installed-binary qualification was run. | [D53](#source-d53), [D35](#source-d35) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | standard_library | unicodedata.normalize explicitly supplies NFC, NFD, NFKC and NFKD; is_normalized tests a selected form. Python 3.14's database is UCD 16.0.0. Canonical and compatibility equivalence are different policies; normalized storage is not automatic, and visual similarity is not equality. | [D35](#source-d35), [D55](#source-d55) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | language | f-strings evaluate embedded expressions in their lexical context from left to right and produce text; conversions and formatting can invoke user methods and effects. They are evaluated expressions, not inert substitution of untrusted templates. | [D37](#source-d37), [D38](#source-d38) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | format(value, spec), str.format and string.Formatter supply width/alignment, precision and type-specific presentation. __format__, attribute/subscript lookup and !s/!r/!a conversions can invoke user code; malformed fields/specifications or wrong return types can fail. The n presentation is locale-sensitive; limited precision may lose round-trip information. No bounded-output or rollback guarantee is inferred. | [D38](#source-d38), [D41](#source-d41), [D42](#source-d42) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | re supports str or bytes patterns without mixing the two, backreferences, fixed-length lookbehind, and backtracking; atomic groups/possessive quantifiers restrict backtracking locally. Invalid patterns raise PatternError; no match is not an error. re.sub callbacks run per non-overlapping match. The inspected API supplies no general linear-time or timeout guarantee; regex's separate timeout API is not a re guarantee. | [D39](#source-d39), [D53](#source-d53) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | standard_library | struct.pack/unpack/calcsize expose format, endian, size and alignment; <, > and ! use standard sizes without automatic padding, whereas the default @ is native. unpack requires exact buffer length; unpack_from permits a larger buffer, iter_unpack requires a multiple. Out-of-range integer packing raises struct.error. pack_into mutates a supplied buffer: alias visibility and failure atomicity must not be inferred from pack's returned bytes. | [D40](#source-d40) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | language | str indices and slices count code points, not bytes, scalars guaranteed valid, or graphemes. Indexing outside range raises IndexError; slice bounds clip, negative indices count from the end, and zero step is invalid. A slice can split a grapheme; it does not validate or normalize. | [D16](#source-d16), [D36](#source-d36) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | str.find returns the lowest code-point index or -1; index instead raises ValueError when absent, and start/end follow slice notation. Literal matching does not normalize: canonically equivalent spellings can differ until an explicit normalization policy is applied. No search complexity or allocation bound was established. | [D16](#source-d16), [D55](#source-d55) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | str.split returns a list: explicit separators preserve empty fields; whitespace mode collapses runs and drops edge empties. str.join returns text and rejects non-str elements with TypeError. This materializes results, not a borrowed-view API; exact allocations are unqualified. The docs recommend join/StringIO over repeated immutable concatenation. | [D16](#source-d16) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | int parses base 2..36 or prefix-detecting base 0, with documented signs/underscores/Unicode decimal digits; invalid integer text raises ValueError. float's grammar accepts decimal, inf and nan, not locale commas; numeric overflow conversion can raise OverflowError. CPython bounds non-power-of-two int/text digit conversion (default 4300), also affecting output. format's n is locale-aware, precision-limited formatting is not lossless; finite float repr and hex/fromhex have documented round-trip roles. Decimal(string) and Decimal(float) have different exact inputs. | [D41](#source-d41), [D58](#source-d58), [D16](#source-d16), [D38](#source-d38), [D45](#source-d45), [S10](../profiles/python.md#source-s10) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | partial | locale.setlocale(LC_COLLATE, name), strcoll and strxfrm supply host-locale ordering through the C/POSIX locale implementation, separate from code-point comparison. Names/availability vary by platform; unsupported selection raises locale.Error, and setlocale is usually not thread-safe. No portable collation-data version is pinned by this API/documentary packet; reproducible ordering needs the host/data version recorded. | [D42](#source-d42) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | standard_library | str.encode, bytes.decode and codecs name encodings and error policies: strict raises Unicode errors; ignore/replace are lossy; surrogateescape/pass have special round-trip/invalid-scalar implications. Codec lookup can fail and registered error handlers execute callbacks. Incremental decoders retain incomplete input and require final=True to flush or report terminal errors. Whole-buffer conversion and streaming state have different memory/lifecycle costs; no automatic normalization. 2026-10-12: from Python 3.15, open() and similar text I/O without an encoding use UTF-8 instead of the locale encoding (PEP 686), revertible with PYTHONUTF8=0. | [D36](#source-d36), [D55](#source-d55), [D59](#source-d59) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | standard_library | base64 supplies Base16/32/64/85 variants. b64decode defaults to discarding non-alphabet input before checking padding; validate=True rejects it, and bad padding raises binascii.Error. URL-safe Base64 changes two alphabet characters but may retain '='. Base16 lowercase acceptance is opt-in via casefold. Encoding produces bytes, not encrypted or authenticated data; select the exact variant and strictness. | [D43](#source-d43) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | third_party | NumPy 2.5 provides explicit int8/int16/int32/int64 dtypes; the scalar reference states ranges -2^(n-1)..2^(n-1)-1. C-like aliases and pointer-sized types are platform-dependent; dtype records width/byte order. These are separately installed NumPy values, not Python int or a portable native-memory serialization promise. Standard struct formats provide an alternative byte-boundary representation, not fixed-width arithmetic. | [D48](#source-d48), [D54](#source-d54), [D40](#source-d40) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | third_party | NumPy 2.5 provides uint8/uint16/uint32/uint64 with ranges 0..2^n-1 and array/scalar arithmetic. Explicit dtype selection matters: reductions can promote narrow operands, while C-like aliases depend on platform. Python int has no separate unsigned arithmetic type. struct's unsigned fields are a checked encoding alternative, not an unsigned core operator mode. | [D48](#source-d48), [D54](#source-d54), [D50](#source-d50), [D40](#source-d40), [S1](../profiles/python.md#source-s1) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | partial | NumPy 2.5 seterr(over='raise') documents FloatingPointError for overflowing integer-scalar multiplication (int16 example). This is provider/configuration-scoped, not a general checked-array contract; integer prod instead documents modular overflow without error. Python int grows rather than overflowing at a fixed width; int.to_bytes/struct detect range failure only at conversion. Error modes can warn, log or call user code and must be fixed for a comparison. | [D49](#source-d49), [D50](#source-d50), [S1](../profiles/python.md#source-s1), [D16](#source-d16), [D40](#source-d40) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | third_party | NumPy 2.5 prod explicitly specifies modular integer arithmetic with no overflow error. Its dtype controls the accumulator/result, and default narrow-integer promotion can change the modulus. This is a named reduction contract, not a promise for every NumPy conversion, mixed-dtype operator, or Python int. Freeze dtype and operation before comparing overflow policies. | [D50](#source-d50) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | Python's unbounded int and NumPy clip were inspected. clip clamps existing values to chosen endpoints and permits in-place output, but it does not establish overflow-safe saturating addition/multiplication; clamping a value after fixed-width wrap can give the wrong endpoint. No named saturation API or inspected complete arithmetic recipe is established in this packet. This is unresolved, not absence or hypothetical constructibility. | [S1](../profiles/python.md#source-s1), [D48](#source-d48), [D51](#source-d51) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | language | Python int has unbounded range limited by available memory, rather than fixed-width overflow. Bit operations model infinitely extended sign bits. This is not a constant-time/storage promise, and CPython's separate int/text conversion limit can reject displaying a successfully computed value. | [S1](../profiles/python.md#source-s1), [D16](#source-d16) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | float is machine-level double precision; the tutorial describes typical IEEE-754 binary64/53-bit precision, not an unconditional all-host format guarantee. Infinities/NaNs exist, decimal fractions can round, and equality/formatting need care. Range/overflow depend on implementation and operation: math's domain/overflow exceptions are separately documented. No universal correctly-rounded operation set or NaN-payload contract is inferred. | [S1](../profiles/python.md#source-s1), [D45](#source-d45), [D41](#source-d41), [D46](#source-d46) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | standard_library | decimal.Decimal is immutable base-ten arithmetic with context precision, rounding, exponent bounds, sticky flags and optional traps. String construction preserves input digits; float construction exactly preserves the already-rounded binary value, and arithmetic applies context precision. DefaultContext uses 28 digits/half-even with Overflow, InvalidOperation and DivisionByZero traps. Malformed input can yield NaN if its trap is disabled; context changes and unreset flags affect observations. | [S10](../profiles/python.md#source-s10) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | standard_library | fractions.Fraction supplies exact rational arithmetic with normalized coprime integer numerator and positive denominator, subject to memory limits; denominator zero raises ZeroDivisionError. Fraction(float) preserves the binary value rather than the intended decimal spelling. limit_denominator is an explicit approximation, not exact storage. Generic as_integer_ratio conversion can invoke user code and assumes its documented ratio contract. | [D44](#source-d44), [S1](../profiles/python.md#source-s1) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | language | complex represents real and imaginary parts as machine-level doubles with their range/precision caveats, not exact algebraic numbers. Core arithmetic values are distinct from cmath's standard-library transcendental functions. cmath uses signed zero to choose the side of a branch cut; coercion can invoke __complex__/__float__. No provider-independent branch-cut result can ignore that sign. | [S1](../profiles/python.md#source-s1), [D56](#source-d56) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | NumPy 2.5 documents SIMD kernel compilation and CPU-feature dispatch, with baseline fallbacks; NEP 38's universal intrinsics are C macros used inside ufunc implementations. This establishes native acceleration, not a stable Python-level lane type/operation/width contract. No such exposed lane API was established here; automatic vectorization and vector-lane programmability must not be conflated. | [D52](#source-d52), [D57](#source-d57) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | Python int bitwise operations act as infinite-width two's complement. Negative shift counts raise ValueError; left shift multiplies and right shift floor-divides by 2**n, so signed right shift preserves the sign mathematically. Counts are not masked to a fixed machine width. Large left shifts consume resources; exact implementation resource-failure thresholds remain unqualified. | [D16](#source-d16), [S1](../profiles/python.md#source-s1) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | math supplies sqrt, powers, logs and trigonometric functions; cmath is separate for complex domains. In CPython most math functions wrap platform C libm: invalid domains raise ValueError and overflowing results OverflowError; signaling-NaN behavior is unspecified. math.pow converts to float unlike exact integer **. Accuracy is function-specific (hypot under 1 ulp; fsum may double-round on some builds), not a universal correct-rounding guarantee. | [D46](#source-d46), [D56](#source-d56) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | standard_library | statistics supplies mean/fmean, population/sample variance and quantiles. mean and pvariance reject empty input; variance needs two values and uses N-1, while pvariance uses N. quantiles selects exclusive/inclusive interpolation and accepts a singleton since 3.13. mean supports Decimal/Fraction; fmean converts to float. Mixed-type collections are unspecified, NaNs disrupt sorting/counting statistics, and caller-supplied means are not validated. Exact uniform accuracy or streaming-memory bounds are not promised. | [D47](#source-d47) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Callables are values; function bodies retain lexical references, not snapshots of every referenced value. | [S1](../profiles/python.md#source-s1), [D1](#source-d1) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Callables are values; function bodies retain lexical references, not snapshots of every referenced value. | [S1](../profiles/python.md#source-s1), [D1](#source-d1) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Callables are values; function bodies retain lexical references, not snapshots of every referenced value. | [S1](../profiles/python.md#source-s1), [D1](#source-d1) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | A nested function can rebind a variable of the nearest enclosing function scope with nonlocal; without it, assignment creates a local. Free variables are resolved at run time, so closures observe later rebinding (late binding) rather than a snapshot. No synchronization is implied; shared mutation across threads needs locks. | [D61](#source-d61), [D1](#source-d1), [D3](#source-d3) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | A nested function object can be returned or stored and still resolve its enclosing-function bindings after the outer call returns; the function retains them through its closure cells. Retention lasts while the function object is reachable; CPython frees via reference counting/cycle collection. | [D61](#source-d61), [S1](../profiles/python.md#source-s1) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Callables are values; function bodies retain lexical references, not snapshots of every referenced value. | [S1](../profiles/python.md#source-s1), [D1](#source-d1) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | standard_library | functools.partial freezes positional and keyword arguments and returns a callable; extra call arguments append and keywords extend/override. Since 3.14 the Placeholder sentinel reserves positional slots, and calling with unfilled placeholders raises TypeError. | [D62](#source-d62) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | Not established from sources read on 2026-10-12. Checker inference/variance/Literal rules (typing documentation and specification, mypy inference pages), the exceptions reference (BaseException versus Exception) and Hypothesis property testing were targeted but the fetches were rate-limited (HTTP 429). Investigated gap, not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | partial | Generators and coroutines suspend one frame at yield/await and resume once per step; there is no first-class multi-shot or whole-stack continuation capture in the inspected reference. | [S1](../profiles/python.md#source-s1), [S2](../profiles/python.md#source-s2) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | language | Generator frames suspend and resume through the iterator protocol; exhaustion is explicit. | [S1](../profiles/python.md#source-s1) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | language | Generator frames suspend and resume through the iterator protocol; exhaustion is explicit. | [S1](../profiles/python.md#source-s1) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | language | Comprehensions and async-for have dedicated forms; async iteration is distinct from scheduling tasks. | [S1](../profiles/python.md#source-s1), [S2](../profiles/python.md#source-s2) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | language | Comprehensions and async-for have dedicated forms; async iteration is distinct from scheduling tasks. | [S1](../profiles/python.md#source-s1), [S2](../profiles/python.md#source-s2) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Functions support keyword/default/*args/**kwargs and keyword-only parameters; defaults evaluate at definition. | [S2](../profiles/python.md#source-s2) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Functions support keyword/default/*args/**kwargs and keyword-only parameters; defaults evaluate at definition. | [S2](../profiles/python.md#source-s2) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | Functions support keyword/default/*args/**kwargs and keyword-only parameters; defaults evaluate at definition. | [S2](../profiles/python.md#source-s2) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | language | Functions support keyword/default/*args/**kwargs and keyword-only parameters; defaults evaluate at definition. | [S2](../profiles/python.md#source-s2) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | Class instances have identity and protocols; descriptors and indexing hooks can execute user code. | [S1](../profiles/python.md#source-s1) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Class instances have identity and protocols; descriptors and indexing hooks can execute user code. | [S1](../profiles/python.md#source-s1) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | partial | Name mangling is a collision-avoidance mechanism, not a hostile-code confidentiality boundary. | [S1](../profiles/python.md#source-s1) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | Class instances have identity and protocols; descriptors and indexing hooks can execute user code. | [S1](../profiles/python.md#source-s1) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Class instances have identity and protocols; descriptors and indexing hooks can execute user code. | [S1](../profiles/python.md#source-s1) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | language | Class instances have identity and protocols; descriptors and indexing hooks can execute user code. | [S1](../profiles/python.md#source-s1) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | language | Class instances have identity and protocols; descriptors and indexing hooks can execute user code. | [S1](../profiles/python.md#source-s1) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | standard_library | 2026-10-12 correction (was tooling in a Protocol-only group): abc ABCs declare abstract methods/properties separately from implementations, and a subclass cannot be instantiated until all are overridden. typing.Protocol separately declares checker-only structural interfaces; runtime_checkable tests attribute presence only. | [D63](#source-d63), [S3](../profiles/python.md#source-s3) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | tooling | typing Protocol, type parameters, bounds and unions describe checker contracts; runtime validation is separate. | [S3](../profiles/python.md#source-s3) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | standard_library | abc ABCs can supply concrete methods inherited by subclasses, and an abstract method may itself carry an implementation reachable through super(). Subclasses cannot be instantiated until all abstract members are overridden. | [D63](#source-d63) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | standard_library | ABCMeta.register makes a preexisting class a virtual subclass of a preexisting ABC (issubclass/isinstance become true) without checking any methods, without entering its MRO and without enforcing abstract methods. typing.Protocol additionally gives checker-only structural conformance. | [D63](#source-d63), [S3](../profiles/python.md#source-s3) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | partial | functools.singledispatch selects an implementation from a registry keyed by the runtime type of the first argument, including types registered against ABCs. This is runtime dynamic dispatch, not static constraint-selected evidence. | [D62](#source-d62) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | partial | Ordinary method lookup follows one method-resolution order; singledispatch falls back along the argument type's MRO to a more generic registered implementation. ABC registration performs no conformance check, so a registered class can lack required methods. Ambiguity between several matching registered ABCs is not covered by the inspected excerpt. | [D62](#source-d62), [D63](#source-d63), [S1](../profiles/python.md#source-s1) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | Not established from sources read on 2026-10-12. Checker inference/variance/Literal rules (typing documentation and specification, mypy inference pages), the exceptions reference (BaseException versus Exception) and Hypothesis property testing were targeted but the fetches were rate-limited (HTTP 429). Investigated gap, not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Runtime method lookup uses class inheritance and its method-resolution order. | [S1](../profiles/python.md#source-s1) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | language | Runtime method lookup uses class inheritance and its method-resolution order. | [S1](../profiles/python.md#source-s1) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | Runtime method lookup uses class inheritance and its method-resolution order. | [S1](../profiles/python.md#source-s1) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | tooling | typing Protocol, type parameters, bounds and unions describe checker contracts; runtime validation is separate. | [S3](../profiles/python.md#source-s3) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | tooling | typing Protocol, type parameters, bounds and unions describe checker contracts; runtime validation is separate. | [S3](../profiles/python.md#source-s3) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | unknown | Not established from sources read on 2026-10-12. Checker inference/variance/Literal rules (typing documentation and specification, mypy inference pages), the exceptions reference (BaseException versus Exception) and Hypothesis property testing were targeted but the fetches were rate-limited (HTTP 429). Investigated gap, not absence. | unreviewed |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | Not established from sources read on 2026-10-12. Checker inference/variance/Literal rules (typing documentation and specification, mypy inference pages), the exceptions reference (BaseException versus Exception) and Hypothesis property testing were targeted but the fetches were rate-limited (HTTP 429). Investigated gap, not absence. | unreviewed |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | tooling | typing Protocol, type parameters, bounds and unions describe checker contracts; runtime validation is separate. | [S3](../profiles/python.md#source-s3) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | Not established from sources read on 2026-10-12. Checker inference/variance/Literal rules (typing documentation and specification, mypy inference pages), the exceptions reference (BaseException versus Exception) and Hypothesis property testing were targeted but the fetches were rate-limited (HTTP 429). Investigated gap, not absence. | unreviewed |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | Not established from sources read on 2026-10-12. Checker inference/variance/Literal rules (typing documentation and specification, mypy inference pages), the exceptions reference (BaseException versus Exception) and Hypothesis property testing were targeted but the fetches were rate-limited (HTTP 429). Investigated gap, not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | partial | There is no static generic specialization. functools.singledispatch lets a generic function register explicit per-type implementations chosen at run time by the first argument's type (MRO fallback); singledispatchmethod dispatches on the first argument after self/cls. | [D62](#source-d62), [S3](../profiles/python.md#source-s3) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | tooling | typing Protocol, type parameters, bounds and unions describe checker contracts; runtime validation is separate. | [S3](../profiles/python.md#source-s3) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | tooling | typing Protocol, type parameters, bounds and unions describe checker contracts; runtime validation is separate. | [S3](../profiles/python.md#source-s3) |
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
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | finally/with participate in unwinding; cleanup can suppress or replace failure while preserving exception context. | [S2](../profiles/python.md#source-s2) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | finally/with participate in unwinding; cleanup can suppress or replace failure while preserving exception context. | [S2](../profiles/python.md#source-s2) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | finally/with participate in unwinding; cleanup can suppress or replace failure while preserving exception context. | [S2](../profiles/python.md#source-s2) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | partial | CPython combines reference counting and cycle collection; Python permits other memory implementations. | [S1](../profiles/python.md#source-s1) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | partial | CPython combines reference counting and cycle collection; Python permits other memory implementations. | [S1](../profiles/python.md#source-s1) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | tooling | None is an ordinary value; Optional[T] / T \| None annotations make absence an explicit alternative that static checkers enforce, with no runtime enforcement. 3.15 adds a sentinel builtin for distinct markers usable with \| in type expressions. | [S3](../profiles/python.md#source-s3), [D59](#source-d59) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | constructible | Success and failure can be modelled as separate classes (for example dataclasses) in a union and selected with match class patterns; nothing forces callers to inspect the result, and exceptions remain the standard failure route. | [D22](#source-d22), [S3](../profiles/python.md#source-s3), [D19](#source-d19) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | finally/with participate in unwinding; cleanup can suppress or replace failure while preserving exception context. | [S2](../profiles/python.md#source-s2) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Function definitions have no exception-specification clause, and an unhandled exception simply propagates to callers; propagated exception families are not part of a checked call contract. | [S2](../profiles/python.md#source-s2), [D61](#source-d61) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | partial | Exceptions propagate implicitly to enclosing handlers and can be re-raised with preserved context; typed failure values have no dedicated forwarding operator in the inspected reference and must be returned explicitly. | [D61](#source-d61), [S2](../profiles/python.md#source-s2) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | unknown | Not established from sources read on 2026-10-12. Checker inference/variance/Literal rules (typing documentation and specification, mypy inference pages), the exceptions reference (BaseException versus Exception) and Hypothesis property testing were targeted but the fetches were rate-limited (HTTP 429). Investigated gap, not absence. | unreviewed |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | absent | The reference states that Python uses the termination model of error handling: a handler can find out what happened and continue at an outer level, but cannot repair the cause and retry the failing operation except by re-entering the code from the top. | [D61](#source-d61) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | language | finally/with participate in unwinding; cleanup can suppress or replace failure while preserving exception context. | [S2](../profiles/python.md#source-s2) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | assert statements check conditions at run time in debug mode and are omitted under -O; there are no pre/postcondition clauses or proof in the language reference. | [D4](#source-d4) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | constructible | Dataclass __post_init__ validation runs at construction (and again for replace), and frozen dataclasses block ordinary attribute assignment; this emulated discipline does not check invariants after arbitrary mutation of referenced objects. | [D19](#source-d19) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | unknown | The inspected reference and standard-library pages establish no effect typing, effect handlers, capability discipline, purity enforcement, information-flow control or verifier; third-party providers were not qualified in this pass. Investigated gap, not absence. | unreviewed |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | The inspected reference and standard-library pages establish no effect typing, effect handlers, capability discipline, purity enforcement, information-flow control or verifier; third-party providers were not qualified in this pass. Investigated gap, not absence. | unreviewed |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | The inspected reference and standard-library pages establish no effect typing, effect handlers, capability discipline, purity enforcement, information-flow control or verifier; third-party providers were not qualified in this pass. Investigated gap, not absence. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | unknown | The inspected reference and standard-library pages establish no effect typing, effect handlers, capability discipline, purity enforcement, information-flow control or verifier; third-party providers were not qualified in this pass. Investigated gap, not absence. | unreviewed |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | The inspected reference and standard-library pages establish no effect typing, effect handlers, capability discipline, purity enforcement, information-flow control or verifier; third-party providers were not qualified in this pass. Investigated gap, not absence. | unreviewed |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | The inspected reference and standard-library pages establish no effect typing, effect handlers, capability discipline, purity enforcement, information-flow control or verifier; third-party providers were not qualified in this pass. Investigated gap, not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | unknown | The inspected reference and standard-library pages establish no effect typing, effect handlers, capability discipline, purity enforcement, information-flow control or verifier; third-party providers were not qualified in this pass. Investigated gap, not absence. | unreviewed |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | language | Async function and await syntax establish coroutine execution, not automatic task ownership. | [S2](../profiles/python.md#source-s2) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | standard_library | asyncio TaskGroup/timeouts/cancellation define library scopes; swallowing cancellation can break composition. | [S4](../profiles/python.md#source-s4) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | standard_library | asyncio TaskGroup/timeouts/cancellation define library scopes; swallowing cancellation can break composition. | [S4](../profiles/python.md#source-s4) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | standard_library | asyncio TaskGroup/timeouts/cancellation define library scopes; swallowing cancellation can break composition. | [S4](../profiles/python.md#source-s4) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | threading provides shared-memory threads and Lock/RLock even in ordinary GIL builds; CPU-parallel Python execution depends on a free-threaded build and compatible extensions. Unavailable on WASI. | [S5](../profiles/python.md#source-s5), [D3](#source-d3) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | threading provides shared-memory threads and Lock/RLock even in ordinary GIL builds; CPU-parallel Python execution depends on a free-threaded build and compatible extensions. Unavailable on WASI. | [S5](../profiles/python.md#source-s5), [D3](#source-d3) |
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
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | language | Objects expose attributes and type/code metadata; attribute access can run descriptors. | [S1](../profiles/python.md#source-s1) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | language | Objects expose attributes and type/code metadata; attribute access can run descriptors. | [S1](../profiles/python.md#source-s1) |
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
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | standard_library | urllib.request.urlopen supplies HTTP requests and response access; supported schemes and target availability must be scoped separately. | [D8](#source-d8) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | standard_library | http.server supplies server/handler classes but explicitly warns against production use and is unavailable on WASI. Availability is not suitability. | [D9](#source-d9) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | partial | urlopen timeout bounds blocking operations such as connection attempts, using the global default when omitted; this does not establish a total request deadline or async cancellation. | [D8](#source-d8) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | pip/pyproject separate installation and builds; pinned requirement closure can freeze resolution, not all build inputs. | [S7](../profiles/python.md#source-s7), [S8](../profiles/python.md#source-s8) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | partial | A fully pinned requirements closure can record exact versions for replay; pyproject alone is not a frozen lock and build inputs remain separate. | [S7](../profiles/python.md#source-s7), [S8](../profiles/python.md#source-s8) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | pip hash-checking requires hashes across the complete pinned requirement closure. | [S8](../profiles/python.md#source-s8) |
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

## Source D6

[Python sorting techniques](https://docs.python.org/3/howto/sorting.html)

Inspected: Python 3.14.8 list.sort, sorted, key extraction and stability. Checkpoint 003 also inspected Comparison Functions and Strategies For Unorderable Types and Values.

Limits: Selected documentary contracts; no execution, allocation measurement or full comparator-failure audit.

## Source D7

[Python bisect](https://docs.python.org/3/library/bisect.html)

Inspected: bisect_left/right insertion boundaries, search-versus-insertion costs and shared-sequence concurrency warning. Checkpoint 003 also inspected Searching Sorted Lists' index recipe and key parameter behavior.

Limits: Bisection is not by itself an equality/membership result; no execution.

## Source D8

[Python urllib.request](https://docs.python.org/3/library/urllib.request.html)

Inspected: urlopen request/response interface and blocking-operation timeout scope.

Limits: No inference of end-to-end deadlines, async cancellation or production qualification.

## Source D9

[Python http.server](https://docs.python.org/3/library/http.server.html)

Inspected: HTTP serving API, production warning and WASI unavailability.

Limits: Library inclusion is not a recommendation for production deployment; no execution.

## Source D4

[Python return statement](https://docs.python.org/3.14/reference/simple_stmts.html)

Inspected: Early return, finally unwinding and generator return differences. Reinspected 2026-10-03, Python 3.14.8: chapter 7 simple_stmt grammar; sections 7.3 assert, 7.9 break and 7.10 continue, including operand-free syntax and nearest-loop targeting. Checkpoint 003 reinspected 7.2 assignment unpacking and 7.6 return.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D5

[Python recursive stack limit](https://docs.python.org/3.14/library/sys.html)

Inspected: getrecursionlimit/setrecursionlimit and interpreter recursion-depth limitations.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D1

[Python execution model](https://docs.python.org/3.14/reference/executionmodel.html)

Inspected: Binding, nearest scope, global/nonlocal and unbound-local failure.

Limits: Selected documentary review; no execution or benchmark.

## Source D2

[Python collections](https://docs.python.org/3.14/library/collections.html)

Inspected: deque operations, maxlen eviction and indexing costs.

Limits: Selected documentary review; no execution or benchmark.

## Source D3

[Python threading](https://docs.python.org/3.14/library/threading.html)

Inspected: Shared-memory Thread, Lock/RLock, ordinary GIL behavior, optional free-threaded builds and WASI exclusion.

Limits: Selected documentary review; no execution or benchmark.

## Source D10

[Python expression evaluation](https://docs.python.org/3.14/reference/expressions.html)

Inspected: 2026-10-03 UTC; Python 3.14.8 sections 6.3.3 Calls, 6.11 Boolean operations, 6.12 Assignment expressions and 6.16 Evaluation order. Checkpoint 003 additionally inspected section 6.13 Conditional expressions.

Limits: Selected language-reference rules; argument unpacking and short-circuiting qualify simple left-to-right summaries. No execution.

## Source D11

[Python tutorial loop examples](https://docs.python.org/3.14/tutorial/controlflow.html)

Inspected: 2026-10-03 UTC; Python 3.14.8 sections 4.4 break and continue, 4.5 loop else, and 4.6 pass: nested prime-search loops and while True busy-wait construction.

Limits: Documented examples, not measured runtime behavior or a recommendation to busy-wait.

## Source D12

[Python 3.14 interpreter implementation boundary](https://docs.python.org/3.14/whatsnew/3.14.html#a-new-type-of-interpreter)

Inspected: 2026-10-03 UTC; Python 3.14.8 What's New, A new type of interpreter: explicit distinction between C opcode-handler tail calls and unimplemented Python-function tail-call optimization in CPython.

Limits: CPython 3.14 implementation statement, not a survey of alternative Python implementations or a performance measurement.

## Source D13

[Python context-local values are not identifier lookup](https://docs.python.org/3.14/library/contextvars.html)

Inspected: 2026-10-03 UTC; Python 3.14.8 Context Variables and Manual Context Management: ContextVar name, get/set/reset and Context.run.

Limits: Current-context API lookup is related to dynamic state but does not replace the execution model's resolution of ordinary names. No execution or concurrent-isolation test.

## Source D14

[Python FAQ on goto](https://docs.python.org/3.14/faq/design.html#why-is-there-no-goto)

Inspected: 2026-10-03 UTC; Python 3.14.8 Design and History FAQ, Why is there no goto?: explicit absence and the separately documented exception/handler alternative.

Limits: Source-language unrestricted jumps; does not claim absence of debugger control, bytecode manipulation or third-party transformations.

## Source D15

[PEP 315 rejected syntax and existing post-test construction](https://peps.python.org/pep-0315/#notice)

Inspected: 2026-10-03 UTC; rejected PEP 315, Notice and Motivation: existing while True with inner conditional break is the advised do-while alternative. Page last modified 2025-02-01; original proposal targeted Python 2.5.

Limits: Only the documented existing construction is reused with current 3.14 loop rules. Proposed do syntax and proposed continue semantics were rejected and are not Python 3.14 features.

## Source D16

[Python built-in collection contracts](https://docs.python.org/3.14/builtins/stdtypes.html)

Inspected: 2026-10-03, Python 3.14.8: common/mutable sequences, list.sort, tuples/range, memoryview slicing/cast/release/shape/indexing, sets, dictionaries and views. Checkpoint 004: str/bytes/bytearray, code-point indexing/slicing, find/index/split/join, integer shifts/to_bytes and CPython int/text conversion limits.

Limits: Selected primary documentary evidence only; no execution, installation, benchmark or platform qualification.

## Source D17

[Python typing: Final and exhaustiveness](https://docs.python.org/3.14/library/typing.html)

Inspected: 2026-10-03, Python 3.14.8: Final and assert_never; annotations are not general runtime enforcement.

Limits: Selected primary documentary evidence only; no execution, installation, benchmark or platform qualification.

## Source D18

[PEP 591: Final qualifier](https://peps.python.org/pep-0591/)

Inspected: 2026-10-03: The Final annotation and Interactions with other typing features, especially literal-initialized Final names.

Limits: Accepted typing specification; optional checker behavior, not runtime constants.

## Source D19

[Python data classes](https://docs.python.org/3.14/library/dataclasses.html)

Inspected: 2026-10-03, Python 3.14.8: annotated fields, generated methods, frozen/default_factory and replace initialization restrictions.

Limits: Selected primary documentary evidence only; no execution, installation, benchmark or platform qualification.

## Source D20

[Python copy and record replacement](https://docs.python.org/3.14/library/copy.html)

Inspected: 2026-10-03, Python 3.14.8: assignment versus copying, shallow/deep distinction, copy.replace and __replace__ (added 3.13).

Limits: Selected primary documentary evidence only; no execution, installation, benchmark or platform qualification.

## Source D21

[Python enumerations](https://docs.python.org/3.14/library/enum.html)

Inspected: 2026-10-03, Python 3.14.8: Enum members/name/value, iteration, aliases and UNIQUE validation.

Limits: Selected primary documentary evidence only; no execution, installation, benchmark or platform qualification.

## Source D22

[PEP 636: class and enum pattern examples](https://peps.python.org/pep-0636/)

Inspected: 2026-10-03: Matching objects, named attributes, positional attributes, dataclass Click and qualified enum patterns.

Limits: Accepted Python 3.10 tutorial examples; do not infer sealed sums or runtime payload-type enforcement.

## Source D23

[PEP 673: recursive reference example](https://peps.python.org/pep-0673/)

Inspected: 2026-10-03: Use in Attribute Annotations, explicit LinkedList value/next declaration and linked instances; Self subtype restriction.

Limits: Accepted Python 3.11 typing feature; actual node references are ordinary runtime objects, type checking is separate.

## Source D24

[Python ctypes arrays and self-linked structures](https://docs.python.org/3.14/library/ctypes.html)

Inspected: 2026-10-03, Python 3.14.8: Arrays, Pointers, Incomplete Types (cell/next), _CData, _objects and _b_base_.

Limits: Low-level pointer safety/ownership is not inferred from managed-list behavior; no ABI/runtime qualification.

## Source D25

[Python FAQ: list and dictionary implementation](https://docs.python.org/3.14/faq/design.html)

Inspected: 2026-10-03, Python 3.14.8: How are lists implemented in CPython? and How are dictionaries implemented in CPython?

Limits: CPython-specific layout; no measured growth factor, collision resistance or universal Python representation claim.

## Source D26

[CPython deque implementation](https://github.com/python/cpython/blob/3.14/Modules/_collectionsmodule.c)

Inspected: 2026-10-03: deque design comment and block links; fixed blocks joined in both directions.

Limits: Moving 3.14 branch, not a pinned 3.14.8 commit; documentary implementation inspection only.

## Source D27

[Python heap queue and top-k APIs](https://docs.python.org/3.14/library/heapq.html)

Inspected: 2026-10-03, Python 3.14.8: min/max heap operations, nlargest/nsmallest, priority-queue tie guidance, unstable heapsort recipe.

Limits: Selected primary documentary evidence only; no execution, installation, benchmark or platform qualification.

## Source D28

[CPython bounded-candidate selection](https://github.com/python/cpython/blob/3.14/Lib/heapq.py)

Inspected: 2026-10-03: Algorithm notes and nsmallest/nlargest special cases, fixed candidate heap and final candidate sort.

Limits: Moving 3.14 source branch; asymptotic analysis is inferred from this implementation, not a portable API complexity promise.

## Source D29

[Python itertools deduplication recipes](https://docs.python.org/3.14/library/itertools.html)

Inspected: 2026-10-03, Python 3.14.8: unique_justseen/unique_everseen recipe bodies and tee storage caveat.

Limits: Recipes must be composed by the application; no runtime measurements.

## Source D30

[mypy optional exhaustive-match checking](https://mypy.readthedocs.io/en/stable/error_code_list2.html#check-that-match-statements-match-exhaustively-exhaustive-match)

Inspected: 2026-10-03, displayed mypy 2.4.0: exhaustive-match option, missing Enum case, disabled and wildcard controls.

Limits: Requires --enable-error-code exhaustive-match for this mechanism; not Python runtime checking or executed checker qualification.

## Source D31

[NumPy unstable heapsort option](https://numpy.org/doc/stable/reference/generated/numpy.sort.html)

Inspected: 2026-10-03, displayed NumPy 2.5: kind/stable/axis, heapsort complexity/workspace table and result/contiguous-copy notes.

Limits: No package installed or Python 3.14 binary support verified. Quicksort table and later introsort explanation differ; no quicksort complexity claim adopted.

## Source D32

[more-itertools partition API](https://more-itertools.readthedocs.io/en/stable/api.html#more_itertools.partition)

Inspected: 2026-10-03, displayed 11.1.0: partition predicate and ordered false/true examples.

Limits: Selected primary documentary evidence only; no execution, installation, benchmark or platform qualification.

## Source D33

[more-itertools partition implementation](https://more-itertools.readthedocs.io/en/stable/_modules/more_itertools/recipes.html#partition)

Inspected: 2026-10-03, displayed 11.1.0: partition generator, shared iterator, false_queue/true_queue deque routing.

Limits: Queue-retention conclusion is source analysis for this version, not the older tee construction; no thread/reentrancy guarantee or measured memory bound.

## Source D34

[Pyrsistent versioned persistent vectors](https://pyrsistent.readthedocs.io/en/v0.20.0/intro.html)

Inspected: 2026-10-03: PVector append/set retained versions, Evolvers shared-data example, freeze strict=False, Compatibility and Performance.

Limits: Versioned v0.20.0 path despite generic moving-target page heading. Python 3.8+/PyPy3 documentation and pure/C variants are not Python 3.14 qualification; no advertised speed factor adopted.

## Source D35

[Python Unicode normalization database](https://docs.python.org/3.14/library/unicodedata.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: UCD 16.0.0, normalize/is_normalized, canonical and compatibility forms.

Limits: Database-version statement, not an executed Unicode conformance test.

## Source D36

[Python codec policies and incremental state](https://docs.python.org/3.14/library/codecs.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: codec lookup, Error Handlers including surrogateescape/surrogatepass/register_error, IncrementalDecoder.decode(final) and state.

Limits: Selected APIs; no codec fuzzing, memory bound or callback isolation qualification.

## Source D37

[Python formatted string evaluation](https://docs.python.org/3.14/reference/lexical_analysis.html#f-strings)

Inspected: 2026-10-03 UTC; Python 3.14.8: 2.5.7 f-strings, expression order/conversions.

Limits: Source evaluation semantics; no template security audit or execution.

## Source D38

[Python formatting contracts](https://docs.python.org/3.14/library/string.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: Format String Syntax, custom formatting and Format Specification Mini-Language including width/precision, n, and integer/float presentations.

Limits: User formatting hooks and output bounds are not automatically constrained.

## Source D39

[Python regular expression contracts](https://docs.python.org/3.14/library/re.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: text/bytes distinction, Regex Syntax backreferences/lookbehind/atomic/possessive forms, sub callbacks and PatternError.

Limits: No general linear-time or whole-operation deadline guarantee established; no adversarial execution.

## Source D40

[Python packed binary layout](https://docs.python.org/3.14/library/struct.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: pack/pack_into/unpack/unpack_from/iter_unpack/calcsize; Byte Order Size and Alignment; integer range errors.

Limits: No pack_into failure-atomicity or alias-isolation guarantee established; no ABI qualification.

## Source D41

[Python numeric construction and formatting](https://docs.python.org/3.14/builtins/functions.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: int base/input grammar, float grammar/numeric range/coercion, and format __format__ dispatch.

Limits: Numeric-input OverflowError is not blindly generalized to every text-overflow path; custom methods may execute code.

## Source D42

[Python host locale collation](https://docs.python.org/3.14/library/locale.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: C/POSIX implementation, setlocale/Error/thread warning, strcoll/strxfrm, LC_COLLATE and numeric formatting.

Limits: Locale name/data/build not pinned on a runtime; no reproducible cross-host collation claim.

## Source D43

[Python binary base encodings](https://docs.python.org/3.14/library/base64.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: RFC 4648 Base64 validate/padding/altchars, URL-safe alphabet and Base16 casefold/errors.

Limits: Selected variants; no canonical-encoding/security proof or execution.

## Source D44

[Python exact rational values](https://docs.python.org/3.14/library/fractions.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: Fraction constructors, normalized numerator/denominator, zero denominator, as_integer_ratio and limit_denominator.

Limits: Exactness does not imply bounded storage/time or validate a custom ratio provider.

## Source D45

[Python floating point representation limits](https://docs.python.org/3.14/tutorial/floatingpoint.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: representation error, shortest repr round-trip, finite hex/fromhex and typical binary64/53-bit precision.

Limits: Tutorial examples are not newly executed measurements or an all-platform bit-format promise.

## Source D46

[Python mathematical library and precision](https://docs.python.org/3.14/library/math.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: roots/power/log/trigonometric APIs, math.pow conversion, fsum/hypot accuracy, final CPython libm and exceptional-value note.

Limits: Function-specific contracts; no universal correct rounding or observed performance.

## Source D47

[Python descriptive statistics](https://docs.python.org/3.14/library/statistics.html)

Inspected: 2026-10-03 UTC; Python 3.14.8: supported numeric types/mixed-type/NaN warnings, mean/fmean, pvariance/variance, exclusive/inclusive quantiles and singleton change.

Limits: Selected APIs; no statistical suitability, uniform numeric-error bound or memory qualification.

## Source D48

[NumPy numeric dtypes and overflow](https://numpy.org/doc/stable/user/basics.types.html)

Inspected: 2026-10-03 UTC; Displayed NumPy 2.5: explicit bit-sized types versus C aliases, dtype width/byte order, conversions and Overflow errors.

Limits: Rolling documentation; no NumPy installation, artifact pin or Python 3.14 binary support qualification.

## Source D49

[NumPy scalar overflow handling](https://numpy.org/doc/stable/reference/generated/numpy.seterr.html)

Inspected: 2026-10-03 UTC; Displayed NumPy 2.5: integer-scalar applicability, ignore/warn/raise/call/log modes and int16 multiplication failure example.

Limits: Not a blanket checked-array promise; no runtime state/concurrency test.

## Source D50

[NumPy modular product reduction](https://numpy.org/doc/stable/reference/generated/numpy.prod.html)

Inspected: 2026-10-03 UTC; Displayed NumPy 2.5: dtype accumulator promotion, out, empty product and Notes' modular integer overflow contract.

Limits: Only this operation's documented arithmetic; no general dtype-cast or operator extrapolation.

## Source D51

[NumPy clipping is not a saturation proof](https://numpy.org/doc/stable/reference/generated/numpy.clip.html)

Inspected: 2026-10-03 UTC; Displayed NumPy 2.5: endpoint clipping/minimum-maximum equivalence, unchecked endpoint order, out alias and example.

Limits: Post-computation clipping alone does not establish overflow-safe saturating arithmetic.

## Source D52

[NumPy SIMD dispatch layers](https://numpy.org/doc/stable/reference/simd/index.html)

Inspected: 2026-10-03 UTC; Displayed NumPy 2.5: universal intrinsic code, baseline/dispatched kernels, compiler/CPU selection.

Limits: Native implementation acceleration is not a stable Python lane API or measured speedup.

## Source D53

[regex grapheme and timeout provider](https://pypi.org/project/regex/2026.9.29/)

Inspected: 2026-10-03 UTC; regex 2026.9.29 metadata: Matthew Barnett/Python >=3.10; Unicode 18.0.0, PyPy warning, matching a single grapheme with X, concurrency and whole-operation timeout sections.

Limits: Versioned provider description; no install, Unicode test suite or measured timeout guarantee. Keep separate from Python re and unicodedata 16.0.0.

## Source D54

[NumPy signed and unsigned scalar widths](https://numpy.org/doc/stable/reference/arrays.scalars.html)

Inspected: 2026-10-03 UTC; Displayed NumPy 2.5: Integer types, signed/unsigned widths/ranges and Linux x86_64 alias labels.

Limits: Platform-labeled aliases do not establish every host C ABI; no memory-layout/interop execution.

## Source D55

[Python Unicode comparison and conversion examples](https://docs.python.org/3.14/howto/unicode.html)

Inspected: 2026-10-03 UTC; Python 3.14.8 HOWTO release 1.12: string/ord code points, encoding policies, Comparing Strings normalization examples and incremental-read motivation.

Limits: Illustrative constructions; no grapheme segmentation or normalization-by-storage inference.

## Source D56

[Python complex functions and signed zero](https://docs.python.org/3/library/cmath.html)

Inspected: 2026-10-03 UTC; Displayed Python 3.14.8: conversion hooks, complex function inventory and signed-zero branch-cut examples.

Limits: Versioned /3.14 route returned Internal Error once; /3 fallback displayed same version. No universal host numeric qualification.

## Source D57

[NEP 38 SIMD rationale and C boundary](https://numpy.org/neps/nep-0038-SIMD-optimizations.html)

Inspected: 2026-10-03 UTC; Abstract, Motivation and scope, Usage and impact, diagnostics, intrinsic macros/fallbacks, Detailed description and reuse limits.

Limits: Historical design rationale; aspirational accuracy/performance/binary-size text is not a current measured guarantee.

## Source D58

[Python integer conversion failure example](https://docs.python.org/3.14/tutorial/errors.html#handling-exceptions)

Inspected: 2026-10-03 UTC; Python 3.14.8: 8.3 Handling Exceptions, documented int(input) and file-text conversion ValueError handlers.

Limits: Illustrative failure handling, not a run in this packet.

## Source D59

[What is new in Python 3.15](https://docs.python.org/3/whatsnew/3.15.html)

Inspected: Lazy imports, comprehension unpacking, UTF-8 default (PEP 686), unary plus literal patterns, frozendict (PEP 814: not a dict subclass, order-insensitive equality, hashable when contents are), sentinel builtin (PEP 661, usable with | in type expressions), abi3t free-threaded stable ABI.

Limits: Release summary; typing PEPs 728/747/800 only named.

## Source D60

[Python 3.15.0 release page and schedule](https://www.python.org/downloads/release/python-3150/)

Inspected: Stable release 3.15.0 dated 2026-10-09; PEP 790 schedule lists final 2026-10-09.

Limits: Release metadata only.

## Source D61

[Python 3.15 execution model](https://docs.python.org/3.15/reference/executionmodel.html)

Inspected: Header 3.15.0: binding/name resolution, free variables resolved at runtime (late-binding example), nonlocal rebinding of nearest enclosing function scope, class-scope exclusion, and 4.3 Exceptions termination model (handler cannot repair and retry the failing operation).

Limits: Language reference; CPython cell representation not described.

## Source D62

[Python functools (3.15 documentation)](https://docs.python.org/3.15/library/functools.html)

Inspected: partial (frozen positional/keyword arguments; Placeholder sentinel since 3.14), singledispatch generic functions dispatching on the first argument type with MRO fallback and ABC registration, singledispatchmethod.

Limits: Fetched page displayed a 3.15.0rc1 header; ambiguity handling between registered ABCs not covered by the fetched excerpt.

## Source D63

[Python abc (3.15 documentation)](https://docs.python.org/3.15/library/abc.html)

Inspected: ABCMeta.register virtual subclasses (isinstance/issubclass true, not in MRO, no method check, abstractmethod not enforced), abstract methods with callable implementations via super(), non-instantiation until abstract members are overridden.

Limits: Fetched page displayed a 3.15.0rc2 header.
