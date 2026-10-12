# Swift detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/swift.md) · [Detail owner](../details/swift.json)

Reviewed: 2026-10-12 UTC. Scope: Rolling Swift language book and evolution sources; platform/interop profile must be pinned before execution. F01/F02 checkpoint005 uses book-main declared Swift 6.4, implemented evolution version markers, and explicitly non-adopted proposal/ABI evidence. F03/F04 checkpoint006 separately identifies book-main declared 6.4, fixed Swift 6.2 sources, rolling stdlib-main implementations, and Swift Collections/Algorithms 1.2.1 external first-party packages. F05/F06 checkpoint007 uses fixed Swift 6.2 implementation sections, book-main declared 6.4, implemented-version evolution records and separately rolling Foundation/Numerics/attaswift provider snapshots. F07/F08/F09 checkpoint008 distinguishes rolling book-main, fixed Swift 6.2 iteration implementations, implemented evolution version markers, and unqualified once-callable/yielding-accessor proposals. F10-F14 checkpoint009 separates rolling book/compiler documentation, implemented Swift 6.0 conformance warnings and the documented Swift 5.x library-evolution model from current provider evidence. 2026-10-12 recheck: Swift 6.4 released 2026-09-15 and is the current release (swift.org install lists 6.4.0); book main still declares Swift 6.4; Swift Collections has advanced to 1.6.0, so the 1.2.1 package claims are dated snapshots.

Core protocols, standard collections and concurrency are itemized; linked lists, allocator profiles and advanced ownership additions remain unqualified. Checkpoint005 freshly reviews all 28 F01/F02 questions, including inherited entries; unresolved proof/tail-call or compile-time contracts stay bounded. Documentary evidence only. Checkpoint006 freshly reviews all 40 F03/F04 questions per language, including inherited cells; source-backed availability is separate from cost, failure, lifetime and backend qualification. Open questions are investigated unknowns, not absence. Checkpoint007 freshly reviews all 30 F05/F06 questions; documentary classifications and investigated unknowns do not qualify runtime behavior or adopt providers. Checkpoint008 freshly reviews all 25 F07/F08/F09 questions including inherited cells; callable effects, lazy evaluation, early-exit cleanup and call construction are scoped separately. No runtime qualification or provider adoption. Checkpoint009 freshly reviews all 33 F10-F14 exact questions, including inherited claims; conformance, laws, extension dispatch, binary compatibility and live replacement remain separate obligations. Documentary proposal only. 2026-10-12 check: reviewed the 81 F03/F04/F07/F12/F15/F23/F24 claims plus absent claims and proposal-status statements. Re-read today: the Swift 6.4 release post, book Compatibility (still Swift 6.4), SE-0413, SE-0446, SE-0447, SE-0474, SE-0488, SE-0499, SE-0527, the @called(once) pitch and the Swift Collections release list; other book/stdlib pages were not re-fetched (WebFetch rate limits). No claim reversed; extended 6 (F04.dynamic_array UniqueArray/RigidArray, F04.slice Span/extracting, F12.interfaces SE-0499, plus status rechecks on F07.once_callable, F23.checked_exceptions and F08.generators) from D239-D243. Embedded Swift's experimental status (F22.freestanding) could not be re-verified and was left unchanged. No execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | Stored local var permits rebinding; assigning through a property can instead invoke accessors or observers. | [D5](#source-d5) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | let prevents rebinding after initialization, not mutation of a referenced class instance. | [D5](#source-d5) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Nested functions use enclosing source scope; closures capture that scope, and do-block declarations are local to the block. | [D9](#source-d9), [D7](#source-d7), [D6](#source-d6) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | standard_library | @TaskLocal/withValue provides dynamically scoped keyed lookup, shadowing and restoration through calls; detached tasks do not inherit it. Ordinary identifiers remain lexical. | [D11](#source-d11) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Inner optional bindings can shadow an outer name; if let x shorthand is implemented since 5.7 and accepts an identifier, not x.member. | [D12](#source-d12) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | language | Local let may be assigned later but must be proven initialized before reading; branch analysis is conservative, not an arbitrary domain proof. | [D5](#source-d5) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | The book's constant declaration is immutable let, including runtime initialization. SE-0359's distinct build-time constraint is returned for revision; _const is not qualified public syntax. | [D5](#source-d5), [D14](#source-d14) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if/guard/switch select statements; ternary and exhaustive if/switch expressions yield values, with restricted contexts and matching branch types in this book snapshot. | [D6](#source-d6), [D7](#source-d7) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | Built-in &&, \|\| and ?? skip an unnecessary right operand; do not generalize this to arbitrary custom operators. | [D8](#source-d8) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | func declares typed parameters/results and direct calls; arguments follow declaration order and external labels are part of the call interface. | [D9](#source-d9) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | return exits the current function; reached defer actions execute on ordinary scope exit in reverse order. | [D6](#source-d6) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | The recursive ArithmeticExpression evaluator directly calls itself; this establishes recursion, not unlimited depth or bounded stack. | [D2](#source-d2) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | Assignment has a () result, not the assigned value: SE-0289 explicitly feeds it through a Void-handling buildExpression. C-style assigned-value chaining is not established. | [D7](#source-d7), [D17](#source-d17) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | SE-0411 orders explicit rvalue arguments left-to-right. Defaults/formal accesses are later; isolated defaults move after formal accesses and the actor hop. Preserve those phases, not a blanket textual-order rule. | [D13](#source-d13) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while tests before every body entry and permits zero iterations. | [D6](#source-d6) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | language | repeat-while enters the body before testing; normal continue proceeds to that continuation test. | [D6](#source-d6), [D10](#source-d10) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | for-in consumes ranges: ... includes the upper endpoint, ..< excludes it; stride(to:) excludes and stride(through:) includes its endpoint. These are library-produced sequences. | [D8](#source-d8), [D10](#source-d10) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for-in obtains a Sequence iterator and repeatedly calls next until nil; its iteration binding is constant. Iterator callbacks can have effects. | [D6](#source-d6), [D10](#source-d10) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | A constant-true while condition gives unconditional repetition by the documented Boolean-condition grammar; break/return/throw or failure can still end execution. | [D6](#source-d6) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | break exits the nearest loop or switch; a labeled break can select an enclosing structured target. | [D10](#source-d10) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | continue skips the remaining body and advances the selected loop, without exiting it; post-test and iterator transitions must be preserved. | [D10](#source-d10), [D6](#source-d6) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | Labels identify enclosing loops for break/continue; nested statement labels must be distinct. They are not arbitrary jump addresses. | [D6](#source-d6) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | Native break grammar allows only an optional label, not a result expression. Result-builder for-in aggregation is a separate transformation, not a value-bearing exit. | [D6](#source-d6), [D17](#source-d17) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | The book documents recursion but no scoped bounded-stack contract was established. Historical tail-call design discussion identifies ABI/cleanup obstacles; it is not an adopted guarantee. | [D2](#source-d2), [D16](#source-d16) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | Loop bodies contain statements, permitting nested loops; per-iteration bindings and distinct labels separate inner/outer work and exits. | [D6](#source-d6), [D10](#source-d10) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | The complete for-in/while/repeat-while grammars have no normal-exhaustion else clause; an explicit completion flag is a construction, not that syntax. | [D6](#source-d6) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | Statement grammar and assert/precondition documentation establish runtime checks, not loop induction or termination verification. Assertions can disappear in production; -Ounchecked also omits preconditions. | [D6](#source-d6), [D15](#source-d15) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | The closed control-transfer grammar has break/continue/fallthrough/return/throw, not arbitrary goto; statement labels name structured enclosing targets. | [D6](#source-d6) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Structures declare named stored properties as products with value semantics; this establishes source representation, not a portable field layout or ABI. | [D19](#source-d19) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Tuples are heterogeneous positional products, optionally labeled; tuple patterns decompose corresponding positions rather than arbitrary record properties. | [D18](#source-d18) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Enumeration cases can carry different associated-value types. Case payloads are source-level alternatives, not a promised C-compatible union layout. | [D2](#source-d2) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | An enum can declare a finite set of named cases without associated values; raw values are optional. | [D2](#source-d2) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Tuple and enum-case patterns introduce bindings, including nested patterns; there is no general stored-property decomposition established by these rules. | [D18](#source-d18) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Patterns select tuple, enum, optional and type structure; expression patterns use ~=. Overloaded comparisons and guards can execute user code. | [D18](#source-d18) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | A switch must cover its value domain; enum cases and suitable compound cases can establish coverage. Arbitrary where conditions or custom matching predicates do not thereby become exhaustive proofs. | [D10](#source-d10), [D18](#source-d18) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | A case where clause restricts a successful pattern by a Boolean condition; matching and guard effects are not a pure logical proof obligation enforced on user code. | [D10](#source-d10) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | indirect enum cases or an indirect enum introduce the indirection needed for recursive associated values; this is not infinitely nested inline storage. | [D2](#source-d2) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | constructible | The documented construction copies a structure to a var then changes selected mutable fields, preserving the original value. Referenced class objects remain shared; this is not deep cloning or dedicated update syntax. | [D19](#source-d19), [D21](#source-d21) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | Comma-separated compound switch cases share a body. Value-binding alternatives must bind the same names with the same types. | [D10](#source-d10) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | partial | An overloaded ~= supplies computed Boolean matching behind an abstraction. This is not an extractor that automatically binds fields from a computed view. | [D18](#source-d18) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | Swift 6.2 InlineArray<N,T> supplies indexed fixed-extent inline element storage with extent in its type. Inline storage need not reside on the stack; deployment support remains version-dependent. | [D20](#source-d20) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | Array grows through amortized constant-time append; reallocation or copy-on-write separation costs linear work. Removal shifts indices, and shared storage or element references must not be mistaken for stable addresses. 2026-10-12 addition: Swift 6.4 also ships UniqueArray (SE-0527) for possibly noncopyable elements: single owner, no copy-on-write, geometric growth with an unspecified factor, and explicit clone() only for Copyable elements; the companion RigidArray has fixed capacity and traps when appending while full. | [D21](#source-d21), [D22](#source-d22), [D239](#source-d239), [D243](#source-d243) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | ArraySlice initially shares storage and preserves base indices, which need not start at zero. It can retain the entire base allocation; mutation uses value-semantic copy-on-write rather than a live mutable alias. 2026-10-12 addition: Swift 6.2 Span (SE-0447) is a Copyable, ~Escapable non-owning view over contiguous storage with a bounds-checked subscript (subscript(unchecked:) skips the check); extracting(_:) (SE-0488) yields a subspan and traps on an invalid range. Unlike ArraySlice it cannot outlive or retain its owner. | [D23](#source-d23), [D240](#source-d240), [D241](#source-d241) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | unknown | Array and InlineArray establish sequence storage, but the inspected sources do not qualify a named rank/shape-aware multidimensional API. Nested containers alone do not establish a shape contract. | [D20](#source-d20), [D21](#source-d21) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | unknown | Neither the standard collection material nor the inspected Swift Collections 1.2.1 inventory establishes a concrete singly-linked list. This is a bounded evidence gap, not ecosystem absence. | [D1](#source-d1), [D25](#source-d25) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | The inspected standard collections and Swift Collections 1.2.1 inventory do not establish a doubly-linked representation. Deque's circular array storage is not linked-list evidence. | [D1](#source-d1), [D25](#source-d25), [D27](#source-d27) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | Inspected collection sources do not establish linkage embedded in user elements with ownership/lifetime obligations. Neither an array deque nor a package name qualifies an intrusive list. | [D25](#source-d25), [D27](#source-d27) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | Array copy-on-write preserves value copies, while Swift Collections advertises persistent hashed trees. Neither inspected route establishes a persistent sequence representation or its update-sharing contract. | [D21](#source-d21), [D25](#source-d25) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Dictionary supplies hashed keys: inspected native storage uses open addressing, with a distinct Cocoa representation. Keys require consistent Hashable/Equatable behavior; iteration is not sorted or insertion-ordered. | [D1](#source-d1), [D34](#source-d34) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | partial | Separate first-party Swift Collections 1.2.1 supplies OrderedDictionary. Its documented model preserves insertion/user-managed order, not sorted-key order; the detailed introduction is historical rather than a current failure-contract audit. | [D25](#source-d25), [D28](#source-d28) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | Set supplies uniqueness using Hashable and equality, with no iteration-order guarantee. Mutating referenced state used by hashing/equality is not made safe by collection value semantics. | [D1](#source-d1) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | partial | Swift Collections 1.2.1 Deque is a separate first-party circular-buffer collection with append/prepend and removal at either end. Value semantics use copy-on-write; its elements are not necessarily contiguous. | [D25](#source-d25), [D27](#source-d27) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | partial | Swift Collections 1.2.1 names Heap as an array-based min-max priority queue. Its provider boundary is established; exact tie, allocation-failure and operation contracts were not independently qualified from the inaccessible implementation routes. | [D25](#source-d25) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | Normal array/slice indexed access requires a valid non-end index and traps on violation. Unchecked optimization can assume preconditions rather than enforce them; this is not guaranteed safe unchecked access. | [D22](#source-d22), [D23](#source-d23), [D15](#source-d15) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | IndexingIterator holds a collection value, so Array traversal and a separately mutated value interact through copy-on-write. Saved indices have different mutation rules; Dictionary removal/rehashing can invalidate them, without universal stale-index detection. | [D22](#source-d22), [D21](#source-d21), [D34](#source-d34) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Array(repeating:count:) repeats one supplied value with nonnegative count, not a fresh initializer call per position. Repeating a class reference aliases that object; allocation-failure recovery is unqualified. | [D21](#source-d21) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | sort(by:) mutates with stable O(n log n) sorting; throwing comparisons may leave elements reordered but none lost. Inspected main implementation allocates temporary storage; copy-on-write may add allocation, so in-place does not mean constant auxiliary space. | [D24](#source-d24) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | sorted(by:) constructs a sorted Array without reordering the input container. It allocates result storage and copies element values, not referenced objects; comparator side effects outside the container are not rolled back. | [D24](#source-d24) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | sort and sorted explicitly guarantee preservation of the relative order of elements equivalent under a valid ordering predicate; stability is a public contract, not merely the current algorithm's accident. | [D24](#source-d24) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | Inspected standard sort contracts are stable; the Algorithms package route did not establish a named unstable API with both time and memory guarantees. No ecosystem-wide absence is claimed. | [D24](#source-d24), [D26](#source-d26) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | sort(by:) or sorted(by:) can compare derived properties. Key extraction inside the comparator may run repeatedly; the inspected contract does not promise one key computation per element. | [D24](#source-d24) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | The comparator must define a strict weak ordering; violating it has no qualified detection/recovery guarantee. Ordinary floating < with NaNs fails this obligation in general, so a suitable total/weak ordering policy is required. | [D24](#source-d24) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | firstIndex(of:) and firstIndex(where:) return the first matching index or nil. The documented scan is O(n); predicate throwing and external effects retain their own behavior. | [D33](#source-d33) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | partial | Algorithms 1.2.1 partitioningIndex searches an already false-then-true predicate partition: logarithmic on random-access collections, linear otherwise. It returns a boundary, possibly endIndex, not a membership proof or a selected equal duplicate. | [D26](#source-d26), [D29](#source-d29) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | partial | For sorted data, partitioningIndex with monotone >= key or > key predicates derives lower or upper bounds respectively. This is an inference from its boundary contract; endIndex and equality still require separate handling. | [D29](#source-d29) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | partition(by:) rearranges false before true and is unstable; swapping can leave partial mutation if the predicate throws. Copy-on-write can allocate. Algorithms 1.2.1 separately supplies stablePartition and allocating partitioned alternatives. | [D33](#source-d33), [D29](#source-d29) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | partial | Algorithms 1.2.1 min/max count variants return stable sorted top-k results. The guide states O(k log k + nk) for its small-k path but switches to full sorting above its threshold; avoiding full sort is not universal. | [D26](#source-d26), [D30](#source-d30) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | partial | Algorithms 1.2.1 uniqued preserves the first occurrence globally, using a seen-key Set, not adjacent-run compaction. Lazy construction is O(1), but traversal accumulates seen keys; eager results also allocate output. | [D26](#source-d26), [D31](#source-d31), [D32](#source-d32) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | Array<UInt8> stores arbitrary octets separately from String; bytes become text only through an encoding choice. UTF-8 views are encoded text, not a validation-free arbitrary-byte string. | [D21](#source-d21), [S1](../profiles/swift.md#source-s1), [D36](#source-d36) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | standard_library | Swift 6.2 String is Unicode text with UTF-8/UTF-16 views, not a promise of one universal physical storage layout. String(decoding:as:) repairs malformed input; validating:as: (since 6.0) instead returns nil. Canonical-equivalence comparison does not mean stored bytes are normalized. | [D36](#source-d36), [D35](#source-d35) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | standard_library | String.unicodeScalars traverses Unicode.Scalar values; utf8 and utf16 instead traverse code units, and ordinary String iteration yields Character grapheme clusters. These views have different counts and boundary units. | [D35](#source-d35) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | partial | String's Character iteration supplies extended grapheme clusters. The inspected book/6.2 String contract does not pin the deployed segmentation-data revision; the attempted version-data source route failed. Freeze a toolchain/Unicode-data pair before version-sensitive segmentation is relied upon. | [D35](#source-d35), [D36](#source-d36) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | platform_api | Corelibs Foundation NSString exposes canonical decomposition/composition (NFD/NFC) and compatibility forms (NFKD/NFKC), implemented through CFStringNormalize. They produce transformed strings; ordinary Swift storage is not implicitly one normalization form. CoreFoundation/Unicode-data version remains a deployment qualification. | [D37](#source-d37) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | language | String literals evaluate embedded expressions with \(...). Custom conversion/interpolation work is not inherently pure or locale-independent formatting; interpolating a value is separate from choosing width, precision or encoding. | [D35](#source-d35), [D36](#source-d36) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | platform_api | Foundation NSString/String(format:) supplies printf-style positional, width/precision and type/length conversions. Callers must match CVarArg values to specifiers and choose locale; this is not static format-type checking. The archived Apple contract warns that %s uses system-dependent encoding. | [D42](#source-d42), [D37](#source-d37) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | Swift Regex (implemented in 5.7) supports typed captures and throwing runtime pattern construction, alongside literal/builder syntax. Ordered choice/backtracking and transform effects are observable; no universal linear-time or memory ceiling is established. Foundation's ICU NSRegularExpression has different Unicode/bridging semantics. | [D40](#source-d40) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | partial | Swift 5.7+ loadUnaligned/storeBytes plus fixed-width bigEndian/littleEndian conversion are low-level building blocks. The caller still chooses offsets, buffer length, type layout and lifetime; trivial-type/native-layout preconditions remain. This is not a supplied portable struct/wire-format schema or automatic bounds-safe pointer parser. | [D41](#source-d41), [D39](#source-d39) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | String slices normally use String.Index at Character boundaries; UTF views expose other units. Invalid/end-index element access traps. Finding a character offset can require traversal; Substring can retain the entire original allocation, so a small slice is not a small-retention guarantee. | [D35](#source-d35) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | platform_api | Corelibs NSString.range(of:options:.literal) returns UTF-16 NSRange positions, with NSNotFound on failure; literal matching does not request normalization. The inspected implementation also returns not-found for an empty needle/range and preconditions search bounds. Do not substitute Swift grapheme indices or assume identical Apple-provider edge behavior. | [D37](#source-d37) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | Swift 6.2 Collection.split returns subsequences, removes delimiter elements and omits empty pieces by default; this is configurable, with nonnegative maxSplits. String subsequences may retain their base. joined(separator:) constructs a new String; predicate effects and output size remain real costs. | [D22](#source-d22), [D36](#source-d36), [D35](#source-d35) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | Fixed-width integer parsing uses ASCII signs/digits, radix 2...36, nil for malformed/overflow and a precondition for invalid radix; formatting is radix-selectable, not localized. Floating description round-trips finite values numerically; NaN text loses payloads. Limited-precision localized formatting is not a round-trip serialization. | [D43](#source-d43), [D39](#source-d39), [D44](#source-d44), [D42](#source-d42) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | partial | Corelibs NSString comparison accepts an explicit Locale; localizedCompare instead uses the current locale. It delegates to CoreFoundation, unlike Swift's locale-insensitive canonical comparison. The selected collation-data revision is unpinned, so locale alone does not establish reproducible ordering. | [D37](#source-d37), [D36](#source-d36) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | platform_api | Corelibs Foundation supports named encodings through NSString. data(using:allowLossyConversion:) returns nil for unavailable/unrepresentable lossless conversion; lossy replacement is opt-in. Standard-library Unicode decoding separately offers repair versus validating:nil. Encoding availability and legacy mappings remain provider-dependent. | [D37](#source-d37), [D36](#source-d36) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | platform_api | Foundation Data supplies Base64 encoding and failable decoding (nil for rejected input); ignoreUnknownCharacters deliberately relaxes validation. Default encoding uses padding. URL-alphabet/omit-padding additions in inspected main carry FoundationPreview 6.3/6.5 availability and are not assumed deployed; canonical pad-bit strictness remains unqualified. | [D45](#source-d45) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | Named signed widths include Int8/16/32/64 with two's-complement bitwise semantics; Int follows 32/64-bit platform word size. Swift 6.0 adds standard-library Int128, requiring supporting runtime deployment. Width does not imply every coder or target provides 128-bit atomics. | [S1](../profiles/swift.md#source-s1), [D38](#source-d38), [D46](#source-d46) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | UInt8/16/32/64 and word-sized UInt supply unsigned arithmetic/bitwise operations; Swift 6.0 adds UInt128 with runtime limits. Ordinary arithmetic checks overflow; &+ / &- / &* explicitly choose modular results. Unsigned is not arbitrary precision. | [S1](../profiles/swift.md#source-s1), [D38](#source-d38), [D46](#source-d46) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | standard_library | FixedWidthInteger.addingReportingOverflow/subtractingReportingOverflow return a truncated partialValue plus an overflow flag, leaving handling explicit. Ordinary integer arithmetic traps on overflow in checked modes; unchecked optimization assumptions are not recoverable errors or a substitute for inspecting the flag. | [D39](#source-d39), [D38](#source-d38), [D15](#source-d15) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | Built-in fixed-width &+ / &- / &* explicitly retain the low-width modular result for signed and unsigned operands. This opt-in differs from ordinary checked arithmetic and does not make division by zero, allocations or arbitrary user-defined operators safe. | [D38](#source-d38), [D39](#source-d39) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | partial | Swift Numerics IntegerUtilities names saturating addition, subtraction, negation, multiplication and shifts, clamping to type endpoints. Its inspected main README explicitly says the module is unreleased/unstabilized. This is a separate first-party package route, not a shipped standard-library arithmetic guarantee or mere clamping conversion. | [D47](#source-d47), [D48](#source-d48) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | third_party | attaswift BigInt/BigUInt uses growing Array-backed limbs with copy-on-write and arbitrary-width arithmetic. Division by zero traps; unsigned subtraction can trap. Allocation/algorithm costs grow with operand size. Evidence is master with 5.4.0 integration guidance, not a successfully inspected 5.4.0 tag. | [D49](#source-d49) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Float and Double provide binary32/binary64-style IEEE representations with rounding, signed zero, infinities and NaNs, not exact real arithmetic. Swift 6.2 source also scopes Float16 and Float80 by target; Float80 is unavailable on Apple silicon. Finite text equality does not establish bitwise NaN/signed-zero preservation. | [S1](../profiles/swift.md#source-s1), [D44](#source-d44) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | platform_api | Foundation Decimal is base-ten arithmetic, not IEEE decimal128: inspected storage uses a 128-bit mantissa and signed 8-bit exponent. NSDecimal arithmetic accepts rounding modes and returns calculation errors including precision loss, overflow, underflow and division by zero; callers must handle them. | [D50](#source-d50), [D51](#source-d51) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | unknown | Swift Numerics' inspected public inventory does not establish an exact rational API; BigInt supplies integer components only. Named SwiftRational source/README routes were inaccessible. Exact normalization, zero-denominator and growth contracts remain unqualified; inspect a pinned provider implementation before choosing it. | [D47](#source-d47), [D49](#source-d49) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | partial | Separate first-party Swift Numerics Complex<RealType> supplies arithmetic and elementary functions. Its exceptional-value model deliberately collapses nonfinite values to one infinite-magnitude/undefined-phase case, unlike ordinary C complex conventions. This is rolling package evidence, not source-language syntax or exact real components. | [D47](#source-d47), [D52](#source-d52) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | standard_library | Implemented SE-0229 supplies SIMD2/3/4/8/16/32/64 with typed lanes, comparisons and masks. Sequence construction requires the exact lane count; custom backing storage is permitted. Exposed vectors do not guarantee one hardware instruction, target-independent layout for every use, or an observed speedup. | [D56](#source-d56) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | standard_library | Swift 6.2 ordinary << and >> are smart shifts: negative counts reverse direction; excessive left shifts produce zero, right overshifts produce zero or -1 by sign. Signed right shifts sign-extend. These are distinct from masking &<< / &>> operations. | [D39](#source-d39) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | partial | Swift Numerics RealModule supplies roots/powers/log/trigonometry outside stdlib; Double implementations delegate to libm. Its real-exponent pow rejects negative bases and 0^0 as NaN, unlike its integer-exponent route. Universal cross-target precision/domain equivalence is not established; pin backend libm and overload. | [D47](#source-d47), [D53](#source-d53), [D54](#source-d54), [D55](#source-d55) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | The inspected Numerics inventory does not establish means/dispersion/quantiles; Apple Accelerate vDSP_meanv documentation routes did not expose a usable empty-input/accuracy contract. Do not infer absence. Next inspect a pinned vDSP or statistical-provider contract, including sample/population denominator and resource bounds. | [D47](#source-d47) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Typed function values can be assigned, passed and returned; compatibility is checked against parameter/result types. | [S6](../profiles/swift.md#source-s6) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Closure expressions provide anonymous functions with inferred types and shorthand arguments; trailing-closure syntax does not change callable semantics. | [D57](#source-d57) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Nested functions/closures retain referenced outer bindings after return. The documented incrementer captures both its amount and running total; immutable unchanged captures may be optimized to copies. | [D57](#source-d57) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Repeated calls mutate captured variables; assigning the same closure aliases that state. This supplies no lock. SE-0302's @Sendable checking restricts mutable/by-reference captures instead of synchronizing them; mode and later concurrency rules matter. | [D57](#source-d57), [D58](#source-d58) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | @escaping permits storing a closure parameter beyond the call; captured references retain its environment. Strong self capture can form an ARC cycle. Nonescaping parameters have a different lifetime restriction. | [D57](#source-d57) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | APIs accept or return statically typed callables with checked parameter and result compatibility. Higher-order use alone supplies no invocation-count or allocation guarantee; escaping and concurrency annotations impose separate restrictions. | [S6](../profiles/swift.md#source-s6), [D57](#source-d57), [D58](#source-d58) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | constructible | The documented makeIncrementer(forIncrement:) factory fixes an amount and returns a capturing callable. This is explicit closure construction, not an automatically curried or placeholder-based call syntax; its mutable total is shared by aliases. | [D57](#source-d57) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | Investigated consuming-parameter clarification and the August 2026 @called(once) pitch. Consuming an ordinary closure parameter does not make its type single-use; the pitch is not release evidence. A released affine callable contract remains unqualified. Check accepted implementation/version and alias rejection before B3 uses it. 2026-10-12 recheck: the @called(once) thread is still a Pitches-category discussion with no SE number or review; classification unchanged. | [D67](#source-d67), [D68](#source-d68) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | standard_library | SE-0300 exposes the current async task's continuation, requiring exactly one resume on every path, not multi-shot stack capture. Checked duplicates trap; dropping without resume warns and leaks a suspended task. Resume schedules executor work rather than running it inline; callback cancellation needs separate coordination. | [D59](#source-d59) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | Swift 6.2 IteratorProtocol has mutating next() returning Element?; nil means exhaustion and subsequent calls remain nil. Advancing one iterator copy invalidates use of another copy under the protocol contract; Sequence does not promise repeatable traversal. | [D60](#source-d60) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | unknown | Investigated AsyncStream's non-suspending yield and SE-0474's accepted, partially implemented yielding accessors. Neither establishes a released general yield-based sequence generator: buffering an async producer is different from suspending its body at each yield. Next inspect a pinned generator provider/compiler contract, including abandoned-frame cleanup, for B6. 2026-10-12 recheck: SE-0474 still reads Accepted, partially available behind CoroutineAccessors; Swift 6.4's SE-0507 borrow/mutate accessors are accessor features, not sequence generators. | [D64](#source-d64), [D69](#source-d69), [D243](#source-d243) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | Swift 6.2 lazy map/filter wrappers retain base and escaping callbacks, doing work on next/index access. They do not memoize results; repeated traversal or lazy collection indexing may repeat effects. Filtering can scan many rejected elements before one result. | [D61](#source-d61), [D62](#source-d62) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | partial | SE-0289 result-builder bodies combine for-in, conditionals and construction when the builder supplies corresponding methods. buildArray collects every iteration's partial result into an array; this is a builder-defined DSL, not a universal lazy list-comprehension contract. | [D17](#source-d17) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | standard_library | Implemented SE-0298 supplies AsyncSequence/AsyncIteratorProtocol and for try await lowering to async throwing next(). A step may suspend and return an element or nil; errors propagate. Task-cancellation response belongs to the iterator implementation, not a promise of immediate termination. | [D63](#source-d63) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | partial | SE-0298's loop lowering has no mandatory close/cancel call on break; cancellation checks and iterator destruction are separate routes. AsyncStream supplies onTermination for stream termination/cancellation, but retaining a stream or producer is not a generic break-to-cleanup guarantee. Resource ownership must be explicit. | [D63](#source-d63), [D64](#source-d64) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | standard_library | Fixed Swift 6.2 LazyMapSequence.map composes transforms over the original base, and LazyFilterSequence.filter combines predicates with short-circuit AND. These specific library specializations avoid nested same-kind wrappers/intermediate results; they do not guarantee all mixed pipelines fuse or eliminate allocations/callback costs. | [D61](#source-d61), [D62](#source-d62) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Swift 6.2 Sequence.map traverses in iterator order, eagerly appending one transformed result per element to a new array; a throwing transform stops the loop without undoing earlier effects. lazy.map defers transformation to demand and may repeat it on repeated access; allocation failure is not a typed callback error contract. | [D60](#source-d60), [D61](#source-d61) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Swift 6.2 Sequence.filter eagerly tests in iterator order and appends matches to a new array; a thrown predicate stops processing. lazy.filter evaluates on demand while scanning rejected elements, with no buffering storage promised by its implementation; repeated index/traversal work can repeat predicates. | [D60](#source-d60), [D62](#source-d62) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | Swift 6.2 reduce is a sequential left fold in iteration order from an explicit initial value; empty input returns that value without calling the closure. reduce(into:) mutates an accumulator. Callback errors propagate; no parallel reassociation is specified, and nonterminating input or growing accumulators remain possible. | [D66](#source-d66) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Declaration argument labels identify arguments; underscore suppresses a label. Labels are distinct from internal parameter names and do not license arbitrary argument reordering. | [S6](../profiles/swift.md#source-s6) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Omitted arguments use declaration defaults at calls. SE-0411 specifies explicit r-values before defaults/formal accesses; isolated defaults run after the hop into callee isolation. Its implemented Swift 5.10 design and IsolatedDefaultValues migration scope are distinct from an unconditional caller-context rule. | [S6](../profiles/swift.md#source-s6), [D13](#source-d13) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | T... accepts zero or more T values exposed as an array. Multiple variadic parameters are allowed; the first parameter following each needs a label. Generic heterogeneous parameter packs are a separate Swift 5.9 feature. | [S6](../profiles/swift.md#source-s6), [D65](#source-d65) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | partial | Swift 5.9 SE-0393/0399 can forward repeat-each packs, including a value whose abstract tuple type contains exactly one unlabeled pack. The tuple base is evaluated once. This evidence explicitly excludes concrete/mixed/labeled tuple expansion and does not establish splatting an arbitrary runtime array. | [D65](#source-d65), [D70](#source-d70) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | language | An argument label requires named spelling in an ordinary declaration call; underscore opts out. The first trailing closure may omit its label, so label-required is not an exception-free keyword-only rule for every closure-call syntax. | [S6](../profiles/swift.md#source-s6), [D57](#source-d57) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | language | The documented multiple-result convention returns one tuple, optionally with element labels; it is not a separate multi-value return channel. An optional tuple differs from a tuple of optional elements. | [S6](../profiles/swift.md#source-s6) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | Class declarations combine stored/computed properties, methods and initialization. Instances are references, not implicitly copied objects; class syntax does not establish value isolation or a stable object layout. | [D19](#source-d19), [D5](#source-d5) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Designated/convenience initializers obey two-phase checks before self use. init? returns an optional and failure propagates through initializer delegation; throwing initializers are also expressible. These rules do not roll back arbitrary external effects performed before failure. | [D71](#source-d71), [D5](#source-d5) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | private/fileprivate/internal/package restrict representation access; public/open expose APIs. private includes same-file extensions of the declaration. Access control is a source boundary, not a sandbox or deep-immutability guarantee. | [S14](../profiles/swift.md#source-s14) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | A some-Protocol result hides one concrete implementation identity while preserving its consistency across returns. Clients use the promised protocol surface; this differs from any-Protocol existential boxing and is not a foreign binary representation guarantee. | [D75](#source-d75), [S14](../profiles/swift.md#source-s14) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | Copyable structs/enums copy their stored values on assignment/passing; standard collections may implement this using copy-on-write. Stored class references still alias their objects. Neither value-type syntax nor let recursively clones mutable referents. | [D19](#source-d19) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | Class references have ===/!== identity tests, separately from Equatable value comparison. Distinct instances can compare equal by a custom ==; structural equality does not entail identical lifetime or shared identity. | [D82](#source-d82) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Stored properties can contain other types: the book's VideoMode contains a Resolution without inheriting from it. Containment of a class value stores a reference; ownership cycles and representation independence do not disappear through composition. | [D19](#source-d19) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Instance/type methods use self and receiver syntax. Value-type mutation requires mutating and a writable receiver; static methods are distinct from overridable class methods. Receiver syntax alone says nothing about dispatch cost. | [D77](#source-d77) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | language | Computed properties execute a getter and optional setter through dot syntax; read-only computed properties still use var. They need not store a value or be cheap, pure or constant merely because access looks field-like. | [D85](#source-d85) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | language | Extensions add methods, computed properties and subscripts outside the original declaration, including to imported types. They cannot add stored properties or override existing functionality; protocol requirements and extension-only helpers are not interchangeable dispatch contracts. | [D72](#source-d72), [D5](#source-d5) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | Types can implement existing operators and declare custom prefix/infix/postfix operators with precedence rules. Implementations participate in typed overload selection; spelling + does not prove associativity, purity, bounds checks or conventional arithmetic behavior. | [D38](#source-d38), [D83](#source-d83) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | language | The type checker resolves overloaded declarations using argument and contextual-result constraints and ranks solutions. This is compile-time selection, not dispatch on every runtime argument; solver work can be exponential in worst-case constraint systems. | [D83](#source-d83) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | Inspected compiler overload constraints and runtime class/protocol metadata establish static overload choice and receiver/conformance dispatch, not a qualified multimethod contract over several runtime arguments. Provider/extension semantics and ambiguity rules remain unqualified; see the checkpoint009 gap and next check. | [D83](#source-d83), [D73](#source-d73) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | language | subscript declarations provide typed, overloadable, multi-parameter getters and optional setters. The Matrix example implements its own index validation; subscript syntax itself supplies neither a universal invalid-index policy nor a constant-time guarantee. | [D78](#source-d78) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Explicitly adopted protocols specify required operations independently of concrete implementations, including accessor requirements. Meeting their signatures is distinct from proving behavioral laws. 2026-10-12 addition: Swift 6.4 (SE-0499) lets ~Copyable/~Escapable types conform to Equatable, Comparable and Hashable through borrowing requirements; synthesis of such conformances is not described by that proposal. | [S2](../profiles/swift.md#source-s2), [D242](#source-d242) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | absent | For ordinary protocols, merely matching requirements does not establish adoption: the book requires an explicit conformance declaration, possibly an empty extension. This scoped nominal rule is not a denial of separately synthesized compiler-marker conformances. | [S2](../profiles/swift.md#source-s2) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | Protocol extensions provide default requirement implementations; a conformer's own requirement implementation takes precedence. Additional extension helpers are not thereby new dynamically dispatched protocol requirements. | [S2](../profiles/swift.md#source-s2) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | language | An extension can add conformance for existing types. Swift 6.0 SE-0364 warns about imported-type/imported-protocol conformances; @retroactive acknowledges the risk, not ownership or conflict safety. Later competing conformances can make the runtime choice indeterminate. | [D74](#source-d74), [D72](#source-d72) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | language | Protocol-constrained generics carry conformance evidence: compiler metadata describes witness-table references for constrained generic parameters. This is dictionary-like implementation selection, not a separate type-class keyword or arbitrary per-call replacement of a type's conformance. | [D73](#source-d73), [D83](#source-d83) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | partial | The runtime expects a globally unique type/protocol conformance, but cross-module retroactive duplicates can violate that expectation. SE-0364 warnings and acknowledgement do not prove uniqueness; constrained extension specialization is a separate selection rule. | [D74](#source-d74), [S2](../profiles/swift.md#source-s2) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | third_party | Equatable states equivalence/substitutability laws, not a proof obligation discharged by conformance. SwiftCheck's documented forAll tests supplied properties with generated inputs and shrinking. This is optional finite property testing, not exhaustive proof or automatic checking of every protocol law. | [D82](#source-d82), [D84](#source-d84) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | A boxed protocol value can invoke its checked requirement surface with a concrete type chosen at runtime; class metadata also supports virtual methods. Boxing/indirection may cost resources. Static extension helpers are not equivalent to protocol requirements. | [D75](#source-d75), [D73](#source-d73) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | any-Protocol boxed values can hide different conforming concrete types behind one usable interface; some-Protocol instead preserves one hidden identity. Only the exposed abstraction is usable without further casts, and boxing can add indirection/allocation. | [D75](#source-d75) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | platform_api | Foundation Bundle.load/loadAndReturnError load executable bundle code through CoreFoundation, with Bool/error failure paths. The inspected corelibs-main implementation makes unload unsupported on non-Darwin. Loading is a platform operation, not portable typed symbol discovery, ABI compatibility or safe replacement. | [D80](#source-d80) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | partial | The documented Swift 5.0/5.1 Apple ABI/module-stability and opt-in library-evolution model permits specified compatible binary-framework updates. Frozen layouts and changed signatures constrain evolution. It is not a universal version-negotiated plugin protocol; the Linux replacement pitch explicitly retains toolchain/platform constraints. | [D79](#source-d79), [D81](#source-d81) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | language | is tests runtime type; as? returns nil on an incompatible downcast. as! instead traps on failure. Casting a reference changes the usable static view, not the underlying object's identity or representation. | [D86](#source-d86) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | Inspected Bundle loading and the replaceable-library pitch do not establish in-process replacement semantics for existing values, active frames or unloading. Binary deployment without client recompilation is not that contract; a pinned dynamic-replacement/provider lifecycle remains the next check. | [D80](#source-d80), [D81](#source-d81) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | A class has at most one superclass, with inherited implementation and explicit overrides. Structs are not class subclasses, and class inheritance is distinct from adopting multiple protocols. | [D5](#source-d5), [D76](#source-d76) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | Multiple class implementation bases are excluded by the one-superclass rule. Protocol extension behavior is a narrower composition alternative without multiple base-object storage; applicable constrained extensions select the most specialized implementation, not a general base-class linearization. | [D5](#source-d5), [S2](../profiles/swift.md#source-s2) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | override is checked against an inherited declaration; final prevents replacement. A throwing method cannot override a nonthrowing method, nor an async method a synchronous one. Signature/effect compatibility is not proof of behavioral substitutability. | [D76](#source-d76), [D5](#source-d5) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | partial | Protocol extensions supply reusable behavior to conformers, including constrained behavior, but cannot inject stored state or change a protocol's inheritance list. This is mixin-like composition, not unrestricted stateful mixin inheritance. | [S2](../profiles/swift.md#source-s2), [D72](#source-d72) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | language | The documented DiceGame construction forwards callbacks through an optional weak class-bound protocol delegate. This is explicit protocol-based forwarding, not generated forwarding of every member; missing/deallocated delegates skip those optional calls. | [S2](../profiles/swift.md#source-s2) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | partial | final prohibits all subclasses, while public but non-open classes restrict subclassing outside their defining module. Those controls bound extension but do not declare an enumerated, exhaustively known class-subtype set like a sealed sum. | [S14](../profiles/swift.md#source-s14), [D76](#source-d76) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Generic structs, enums and classes parameterize types; the book's Stack<Element> is a concrete witness. Constraints apply to admissible arguments; generic declaration syntax alone promises neither specialization nor layout. | [S8](../profiles/swift.md#source-s8) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Functions declare type parameters, as in swapTwoValues<T>. Argument/context inference selects a type satisfying the signature; this does not make an unspecialized generic function a first-class universally quantified closure. | [S8](../profiles/swift.md#source-s8), [D88](#source-d88) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Expression-local bidirectional inference can omit variable, literal and generic argument annotations when context determines them. It remains static checking, and ambiguous expressions require more information. | [D87](#source-d87) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | The documented inference unit is one expression or statement. It is not cross-definition principal-type inference or implicit polymorphic generalization; generic parameters and declaration contracts remain explicit. | [D87](#source-d87) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Superclass, protocol/composition and same-type requirements constrain parameters and associated projections through where clauses. They establish type relations and available operations, not behavioral laws or arbitrary logical predicates. | [D88](#source-d88) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | language | SE-0452, implemented in Swift 6.2, admits Int generic parameters for types/functions and same-value requirements. Arguments are integer literals or integer generic parameters, not arbitrary let values or arithmetic expressions. Metadata/back-deployment constraints remain separate. | [D89](#source-d89) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | partial | Selected standard types have compiler-supported covariance, including Array/Optional and Dictionary values; this is not user-declared variance for arbitrary generic types. SE-0309 also enumerates covariant existential-result positions while restricting noncovariant associated-type use. | [D90](#source-d90), [D91](#source-d91) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | tooling | The optimizer may specialize visible generic bodies when concrete types are known; whole-module optimization can enlarge visibility. Shared generic implementations remain valid. These conditions do not guarantee specialization at every call, a speedup, or bounded binary growth. | [D92](#source-d92), [D100](#source-d100) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Named class, struct and enum declarations supply type identity; matching members do not merge declarations. A typealias only renames an existing type. | [D87](#source-d87) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | Tuple and function types use their component structure; tuple labels participate in compatibility while function argument labels do not. This does not make arbitrary record/class shapes interchangeable. | [D87](#source-d87) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | unknown | The inspected type grammar and generics roadmap did not establish an untagged alternative type. Enum or Bow Either tags are not this exact contract; a concrete union checker/provider remains unqualified. | [D87](#source-d87), [D94](#source-d94) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | language | A protocol composition P & Q combines simultaneous requirements and may include one superclass. It creates no new nominal protocol and is not an unrestricted intersection of arbitrary concrete types. | [S2](../profiles/swift.md#source-s2) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | language | Optional<T> separates absence from a present value. Binding, optional access or a fallback handles absence; force-unwrapping nil traps. Implicitly unwrapped optionals retain that runtime failure boundary. | [S1](../profiles/swift.md#source-s1) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | partial | if/guard optional binding and conditional as? casts expose a nonoptional or more-specific binding along the successful path. A bare is test does not itself recast the original variable; forced as! can fail at runtime. | [S1](../profiles/swift.md#source-s1), [D86](#source-d86) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | partial | Any payloads can be checked by casts; dynamicCallable adds typed desugaring hooks for library-managed foreign dynamic values. Swift's hook does not prove a bridge sound or specify all foreign errors; as? checks may fail and as! traps. | [D86](#source-d86), [D93](#source-d93) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | Closed tuple structure and protocol requirements do not establish open-row abstraction preserving an unknown remainder. Current type/generic grammar and the generics roadmap supplied no inspected row-polymorphic construction. | [D87](#source-d87), [D94](#source-d94) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | language | A protocol's associatedtype is selected by each conformance, explicitly or by inference; Container.Item is the inspected witness. Constraints and same-type relations can refer to that selected member, without supplying value-level proofs. | [S8](../profiles/swift.md#source-s8), [D88](#source-d88) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | Current generic constraints and the compiler-author GADT design discussion do not establish constructor-specific type-index refinement with a checked eliminator. A generic enum or phantom parameter alone is insufficient; a concrete current encoding remains to be qualified. | [S8](../profiles/swift.md#source-s8), [D95](#source-d95) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | third_party | Bow 0.8.0 emulates constructor abstraction with Kind<F,A>, witness types and partial-application wrappers. Its fix operation force-casts; the compiler does not enforce the one-to-one witness correspondence. This is a concrete external encoding, not native HKT syntax. | [D96](#source-d96) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | third_party | Bow FunctionK stores a transformation object whose invoke<A> remains generic when the object is passed or composed. This provides a concrete polymorphic-method encoding, not unrestricted rank-N closure types; Bow's Kind encoding retains its cast discipline. | [D97](#source-d97), [D96](#source-d96) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | Integer generic constants do not establish dependence on ordinary runtime values: SE-0452 rejects ordinary let constants and general expressions as arguments. Neither current requirements nor the historical dependent-typing discussion supplies a qualified general dependent checker. | [D89](#source-d89), [D94](#source-d94) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | unknown | Protocol/same-type constraints and runtime preconditions do not establish statically checked logical predicates on values. The inspected generic grammar and compiler checking architecture do not qualify a refinement verifier or its trust/escape boundary. | [D100](#source-d100) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | partial | Generic aliases/type application and associated-type projection compute restricted type expressions, including S.Iterator.Element with same-type constraints. This is not an arbitrary type-level evaluator or general arithmetic over integer parameters. | [D88](#source-d88), [S8](../profiles/swift.md#source-s8), [D89](#source-d89) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | Noncopyable values and consuming operations restrict duplication, but automatic destruction/discard is not a requirement to perform exactly one application-level use. SwiftSessions documents dynamic linearity checks. A static exact-use contract beyond these mechanisms remains unestablished. | [D98](#source-d98), [D99](#source-d99) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | Generic constraints and compiler SIL verification are not user proof terms checked by a documented proof kernel. Neither the language-requirement route nor inspected compiler architecture establishes that trusted boundary. | [D100](#source-d100) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | The inspected compiler architecture and generics material do not identify a totality checker with a documented admitted subset and escapes. Successful type checking, optimization and session sequencing cannot be counted as termination proofs. | [D100](#source-d100), [D94](#source-d94) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | third_party | SwiftSessions' typed Endpoint continuations and duality constrain binary send/receive order beyond payload types. Its README targets Swift 5.10+ and documents dynamic linearity checking; proposed future noncopyable checking is not credited. Delivery, cancellation and liveness remain separate. | [D99](#source-d99) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | A module is an importable distribution/compilation unit containing source declarations. Packages group modules through the build system; package configuration is not itself a source-language module value. | [S14](../profiles/swift.md#source-s14), [D101](#source-d101) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | open/public/package/internal/fileprivate/private govern who may name or extend declarations, subject to type/member access rules. Package and module boundaries come from builds; visibility is not filesystem or process authority. | [S14](../profiles/swift.md#source-s14) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Module-qualified names such as Chess.playGame disambiguate identically named declarations in different imported modules. Qualification does not create a separate security boundary. | [D101](#source-d101) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | tooling | Compiled modules/libraries expose interfaces to clients. Swift's documented library-evolution mode and emitted textual interfaces support separate distribution and module stability under stated compiler/platform rules; they do not promise a universal target-independent ABI. | [D79](#source-d79) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | Importable modules and generic protocol implementations do not themselves construct modules from module parameters. The inspected module model and generic mechanism supplied no concrete module-functor implementation or provider. | [D101](#source-d101), [S8](../profiles/swift.md#source-s8) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | The no-back-dependency statement in Modules.md is explicitly an unmaintained Swift 1.0 plan, not current evidence. Current Xcode 16+ documentation describes dependency-order module builds, but does not establish accepted recursive modules with predictable initialization. Keep B9's acyclic interface baseline; reopen with a pinned compiler/build cycle-admission and initialization witness, including early access and failure. | [D101](#source-d101), [D102](#source-d102) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | partial | An emitted .swiftinterface separates the consumable public interface from a compiled library and supports module stability. The inspected workflow generates it from implementation; it is not an independently authored ML-style abstract signature contract. | [D79](#source-d79) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | language | Swift 5.9 SE-0390 makes ~Copyable values statically noncopyable and consumption single-use. This is affine ownership of the value, not exactly-once external effects or uniqueness of every object reachable through it. | [D98](#source-d98) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | language | Swift 5.9 consume ends the previous binding's lifetime and diagnoses subsequent use. Consuming a noncopyable value transfers ownership; copyable arguments can instead be copied, and other reference aliases are not globally invalidated. | [D103](#source-d103), [D104](#source-d104) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | language | Swift 5.9 borrowing parameters share a value without consuming it; implicit copies from that binding require explicit copy. Swift 6.2 owner-derived spans additionally constrain view lifetime and conflicting mutation; shared references do not deeply freeze class objects. | [D104](#source-d104), [D106](#source-d106) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | partial | inout establishes long exclusive access; overlapping access to the same storage is rejected statically or checked dynamically. This rule is not a universal ownership discipline or a cross-thread race detector. | [S15](../profiles/swift.md#source-s15), [D5](#source-d5) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | partial | Swift 6.2 ~Escapable and owner-derived Span properties constrain safe view escape and owner lifetime. Raw-pointer construction and trusted C++ lifetime annotations remain outside that proof; nonescape alone is not a complete arbitrary lifetime relation. | [D105](#source-d105), [D106](#source-d106), [D116](#source-d116) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | partial | Swift 5.6 withUnsafeTemporaryAllocation scopes contiguous temporary storage and its elements, releasing storage on return or throw. This is a bounded buffer-region discipline, not a general multi-allocation arena; element destruction remains explicit, pointer escape unsafe, and stack placement unpromised. | [D111](#source-d111) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Ordinary Copyable structs/enums have value-copy semantics; class assignment shares identity. Collection copy-on-write preserves observable value behavior, not eager allocation. Swift 5.9 ~Copyable and borrowing/consuming rules constrain implicit copying. | [D19](#source-d19), [D98](#source-d98), [D104](#source-d104) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | partial | inout and call-site & use documented copy-in/copy-out semantics, including accessor calls for computed properties. A shared-address optimization must preserve that model. Access remains exclusive for the call; it is not permission to retain a foreign pointer. | [D5](#source-d5), [S15](../profiles/swift.md#source-s15) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Simultaneous accesses to the same storage conflict when one modifies it; inout aliasing is prohibited or dynamically trapped. Shared reads and ordinary class aliases remain allowed, so this is qualified access exclusivity rather than an alias-free heap. | [S15](../profiles/swift.md#source-s15) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | language | ARC classes run deinit before deallocation; retained aliases or strong cycles can postpone it beyond a lexical block. Swift 5.9 noncopyable structs/enums also have destruction, including failure unwinding; explicit discard self suppresses their deinit and requires careful resource handling. | [D110](#source-d110), [D98](#source-d98) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | language | defer registers a block for normal or throwing scope exit, in reverse registration order. The block cannot transfer control or throw out of the defer. Process termination and a scope that never exits are not covered. | [S9](../profiles/swift.md#source-s9) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | Swift spells scope-exit cleanup defer rather than finally: a registered block runs when return, break or an error leaves its scope. It is scoped to registration, not automatically attached to every catch handler. | [S9](../profiles/swift.md#source-s9) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | constructible | The language guide's concrete open-file/defer-close example pairs successful acquisition with scope-exit release across errors. This inspected construction requires registration after acquisition; it is not a universal resource-manager interface or rollback of external effects. | [S9](../profiles/swift.md#source-s9) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | An error cannot escape a defer body, so fallible cleanup must handle it internally rather than replace an already-propagating error. No automatic primary/suppressed-error aggregation follows; fatal termination is outside this ordinary throwing-exit contract. | [S9](../profiles/swift.md#source-s9) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | language | Implemented Swift 6.4 SE-0493 permits await in async-context defer and implicitly waits for the block before return, retaining enclosing isolation. Awaited cleanup can still observe cancellation; completion protection needs the separately available cancellation shield, not merely async defer. | [D107](#source-d107), [D108](#source-d108) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | standard_library | Swift 6.4 shields contextual Task.isCancelled/checkCancellation and shield-installed handlers; Task/UnsafeCurrentTask instance isCancelled still reports actual cancellation. Required runtime changes are not back-deployable. Explicit child cancellation, outer handlers, nontermination and process death remain outside the mask; a cancellation handler alone can race its operation. | [D108](#source-d108), [D109](#source-d109) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | absent | The documented native Swift object model uses ARC, not a tracing managed-heap collector. This scoped absence does not claim that foreign runtimes or custom collectors cannot be embedded. | [S4](../profiles/swift.md#source-s4) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | language | ARC maintains strong-reference ownership automatically. Unmanaged additionally exposes manually balanced retained and unretained handles for foreign interfaces; an opaque pointer itself neither increments ownership nor makes a dangling object safe. | [S4](../profiles/swift.md#source-s4), [D112](#source-d112) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | absent | Native ARC cannot reclaim an unreachable all-strong reference cycle. Weak/unowned edges or explicit cycle breaking are required; this is not a statement about separately embedded foreign collectors. | [S4](../profiles/swift.md#source-s4) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | language | weak references do not keep ARC objects alive and become nil after deallocation. unowned has a different lifetime obligation and is not a substitute for a nullable weak handle. | [S4](../profiles/swift.md#source-s4) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | ARC deinit is a documented pre-deallocation callback, not a demonstrated nondeterministic tracing finalizer. The guide and Unmanaged implementation were inspected, but a current resurrection/finalization contract was not established. Reopen for a consumer needing resurrection or post-GC callbacks; do not infer ecosystem-wide absence. | [D110](#source-d110), [D112](#source-d112) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | ARC documentation and explicit Unmanaged ownership were inspected; neither establishes a supported heap-budget, collection-trigger or pause-bound interface for native Swift. Allocation-policy/provider controls remain unqualified. A latency-sensitive consumer should first pin its runtime and inspect allocator/collector controls; manual release is not a pause guarantee. | [S4](../profiles/swift.md#source-s4), [D112](#source-d112) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | partial | The book guarantees an implicitly converted pointer only during its foreign call; array storage may first be copied into contiguous storage. This supplies scoped address validity, not a general object pin handle, zero-copy guarantee or permission to retain the pointer. Keeping an ARC reference alive alone is insufficient. | [D7](#source-d7) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | standard_library | UnsafePointer/UnsafeMutablePointer and raw buffer APIs permit address access outside ordinary reference checks. Allocation, initialization, alignment, binding and lifetime are caller obligations; withMemoryRebound only temporarily changes binding for its closure. | [D113](#source-d113), [D111](#source-d111) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | partial | Swift 5.6 withUnsafeTemporaryAllocation(byteCount:alignment:) explicitly requests alignment for raw storage usable at a foreign boundary. It does not specify arbitrary Swift record offsets or packing; frozen is an evolution restriction, and the inspected ABI layout design is not a substitute for target qualification. | [D111](#source-d111), [D117](#source-d117), [D118](#source-d118) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | partial | C/C++ interop is documented. Swift 6.2 safe-import rules can bind foreign views to owners; experimental SafeInteropWrappers covers selected top-level pointer shapes. Incorrect foreign annotations, unsupported shapes and escaping unsafe pointers remain caller/ABI obligations, not verified foreign memory safety. | [S13](../profiles/swift.md#source-s13), [D116](#source-d116) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | partial | convention(c) represents a context-free C function pointer and accepts noncapturing functions/closures. Retained callback state can use a separate Unmanaged opaque context with manually balanced ownership; this does not automatically bridge a capturing closure or establish the foreign unregister/release schedule. | [D117](#source-d117), [D112](#source-d112) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | The official Embedded Swift route and primary module-map/assembly discussions were checked without establishing a current Swift inline-assembly operand/clobber contract. A C/assembly shim is an alternative, not proof of native inline syntax. Reopen on a concrete instruction-level consumer and pinned compiler test or supported intrinsic. | [D119](#source-d119) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | Swift 6.0 Synchronization.Atomic supplies loads, stores, exchange, compare-exchange and read-modify-write operations for supported representations. Typed orderings constrain valid combinations of relaxed, acquire, release, acquire-release and sequential consistency; ordinary volatile access is not substituted for synchronization. | [D114](#source-d114) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | Swift MMIO has a concrete external register API, but inspected README and inaccessible implementation routes did not establish its exact volatile/barrier contract. The September 2026 Volatile text is explicitly an awaiting-review pitch. Reopen by pinning MMIO code and target access rules; do not classify thread atomics as device access. | [D120](#source-d120), [D121](#source-d121) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | partial | Official Embedded Swift documentation describes experimental freestanding microcontroller execution with reduced runtime and reflection, including SDK-free use. This compiler subset is not all Swift features, a hosted-library guarantee, or qualification of a particular board, allocator and startup image. | [D119](#source-d119) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | tooling | Swift 6.2 strict-memory-safety mode identifies unsafe uses, supports explicit unsafe expressions and safe/unsafe annotations, and can promote its warnings to errors. Trusted annotations and foreign bodies remain trust boundaries; this is opt-in checking, not a security sandbox. | [D115](#source-d115), [D116](#source-d116) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | language | Optional<T>/T? explicitly represents absence; if-let/guard-let binding checks it before providing T. Force-unwrapping nil traps instead of yielding a recoverable failure; optional storage does not require every caller to handle absence non-fatally. | [S1](../profiles/swift.md#source-s1) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | Result<Success,Failure: Error>, implemented in Swift 5.0, stores success or a typed failure. mapError/flatMap and get support explicit composition or conversion to throwing control flow; storing a Result neither forces inspection nor catches fatal traps. | [D124](#source-d124) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | Swift throw transfers failure to a matching do/catch or propagating caller; defer runs on ordinary scope exit including thrown failure. The book explicitly distinguishes this from Objective-C-style call-stack exception unwinding. No external-effect rollback or recovery from fatalError follows. | [S9](../profiles/swift.md#source-s9) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | language | Swift 6.0 typed throws(E) checks that uncaught thrown values/calls convert to E: Error; ordinary throws means any Error. This checks the failure family, not fatal traps, foreign exceptions or all observable effects. SE-0413 explicitly excludes the unimplemented full closure-inference extension. 2026-10-12 recheck: SE-0413 still reads Implemented (Swift 6.0), with closure thrown-type inference deferred to a FullTypedThrows future direction and rethrows left untyped. | [D122](#source-d122) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | try forwards thrown failure through a throwing caller unless caught; throws(E) can preserve a specific error family in Swift 6.0. try? converts failure to absence and try! traps on failure, so those variants deliberately change the propagation contract. | [S9](../profiles/swift.md#source-s9), [D122](#source-d122) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | Thrown Error can be caught, whereas fatalError halts execution. Assertions are configuration-sensitive and -Ounchecked removes precondition checks while assuming their predicates; fatalError still halts. These are distinct contracts, not a promise that termination executes deferred cleanup. | [S1](../profiles/swift.md#source-s1) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | partial | Foundation's RecoverableError supplies recoveryOptions and attemptRecovery; SE-0112's concrete RecoveryAttempter forwards a selected option to the error's synchronous or callback recovery operation. This is provider-defined recovery after error handling, not a preserved-stack, multi-shot restart or guaranteed recovery success. | [D123](#source-d123) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | Foundation NSError userInfo can preserve an underlying error through NSUnderlyingErrorKey; Swift bridging preserves structured provider information. Error alone does not require a cause chain, and wrapping/rethrowing need not add one automatically. | [D123](#source-d123) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | assert/precondition check programmer-supplied predicates at selected call/body points, not universal pre/postcondition proofs. Assertions may be removed; -Ounchecked also removes precondition checks and assumes truth. fatalError remains a terminating escape, not a proof of a callable's result. | [S1](../profiles/swift.md#source-s1) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | constructible | The book's Animal init?(species:) rejects an empty string and stores accepted species in a let property, a concrete checked value invariant. Broader mutable-component invariants require checks on every authorized mutation path; this example is neither a universal invariant declaration system nor proof across unsafe/foreign writes. | [D71](#source-d71) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | throws(E) constrains propagated failure and async marks suspension-capable function types. These checked dimensions do not enumerate I/O, mutation, authority or resource use; a nonthrowing synchronous function can still have such effects. The scope is Swift typed throws plus documented async, not a general effect calculus. | [D122](#source-d122), [S3](../profiles/swift.md#source-s3) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | partial | Swift 6.0 generic thrown types let a higher-order function preserve its closure's E: Error; rethrows separately expresses dependence on throwing arguments. This abstracts a restricted error effect, not arbitrary effect rows; SE-0413 retains rethrows for error-substitution cases generic typed throws cannot express. | [D122](#source-d122) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | partial | External Swift Effect's inspected README demonstrates @Effect console operations, nested interpretation and withTestHandler interception that suspends an operation until its handler returns a supplied value. Resumption is this provider's operation-return protocol, not general multi-shot continuations or interception of arbitrary unmanaged I/O. Current release compatibility is unqualified. | [D127](#source-d127) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | External first-party Swift System makes a FileDescriptor value the receiver for read/write/close; open obtains it under host OS permissions. This concrete descriptor construction gates that access path, but raw-value construction, aliases and ambient open remain. It is not unforgeable language-level authority containment. | [D125](#source-d125), [D126](#source-d126) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | Compiler @_effects(readnone/readonly) documents optimizer assumptions whose violation can cause undefined behavior, not an inspected checker proving effect-free behavior. Typed throws and actor/concurrency checking constrain different effects. A sound purity-checking provider or exact diagnostic witness remains unestablished; no ecosystem-wide absence is inferred. | [D128](#source-d128), [D122](#source-d122), [S3](../profiles/swift.md#source-s3) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | tooling | Optional CodeQL Swift analysis defines sources, sinks and data/taint flow; inspected password and SQLite queries provide concrete policy checks. Coverage depends on extraction and models. This is review/tool enforcement at selected flows, not type-system noninterference, automatic secret erasure or an in-process authority barrier. | [D129](#source-d129) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | unknown | Inspected Swift compiler semantic/SIL-checking architecture and CodeQL flow analysis, plus bounded verification-provider searches, did not establish a concrete Swift property prover with explicit program semantics and trust boundary. Type checking or a taint query is insufficient. A selected verifier's model and counterexample/proof example must be inspected before B9 proof credit. | [D100](#source-d100), [D129](#source-d129) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | language | Swift async functions can suspend at documented await points without retaining the current execution thread. Await marks possible suspension, not automatic parallelism; the executor decides resumption and general async code has no same-thread promise. | [S3](../profiles/swift.md#source-s3) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | Task<Success,Failure> handles represent an eventual result; await value obtains it or throws, and result exposes Result. The task can keep running without retained handles. Task/Task.detached creation is unstructured, so possessing a future is not proof of parent-scope joining. | [D132](#source-d132) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | language | async-let and task-group children cannot outlive their structured parent scope: the parent waits for completion, including cancellation paths. Cancellation remains cooperative, so an unresponsive child can delay exit. Task initializers and detached tasks are separate unstructured alternatives and must not receive this guarantee. | [S3](../profiles/swift.md#source-s3), [D132](#source-d132) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | language | Task cancellation is cooperative: parent cancellation reaches structured children, and checks or cancellation handlers let work react. Work can continue without observing cancellation; handlers can run concurrently with the operation. Cancellation alone neither undoes effects nor establishes completion, resource release or a hard deadline. | [S3](../profiles/swift.md#source-s3), [D132](#source-d132) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | partial | Swift 5.7 Clock.sleep(until:tolerance:) bounds the requested waiting target using an explicit clock/instant and throws on observed cancellation; tolerance and scheduling preclude a hard completion bound. This sleep operation does not stop unrelated work or turn a task-group race into preemptive termination. | [D131](#source-d131), [D132](#source-d132) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | standard_library | SE-0311 TaskLocal<Value: Sendable> binds a value for a scope and propagates bindings to child tasks; Task initialization copies bindings, while detached tasks do not inherit them. Scoped rebinding avoids shared slot mutation, but Sendable escape hatches or mutable reference internals still require their own safety contract. | [D11](#source-d11), [D132](#source-d132) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | partial | Swift async computations suspend/resume through tasks; SE-0300 continuation adapters let callbacks supply a result/error. They do not preserve an arbitrary synchronous call stack as a multi-shot continuation. Unsafe continuations require exactly one resume; checked variants trap on duplicate resume and warn, but still leak a stuck task, on abandonment. | [S3](../profiles/swift.md#source-s3), [D59](#source-d59) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | partial | External first-party Swift Async Algorithms AsyncChannel.send waits for consumption via iteration. finish/fail or cancellation can release suspended operations; this is not every AsyncStream buffer's behavior. A channel handshake does not bound the number of concurrently spawned producers or total retained memory. | [D130](#source-d130) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | platform_api | Foundation Thread creates native threads sharing the process address space on the inspected corelibs threaded targets. start is single-use; cancel is a flag, not forced termination. This is a host/Foundation facility, not a promise that every Swift target supplies threads. | [D133](#source-d133) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | partial | External first-party Swift Async Algorithms supplies AsyncChannel/AsyncThrowingChannel with suspending send and consumption backpressure. finish/fail releases pending operations; cancellation releases the affected task's send/next, not every other producer. A resumed send is not a durable delivery acknowledgement. | [D130](#source-d130) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | language | Swift actors serialize access to isolated mutable state and queue cross-actor asynchronous work. Scheduling need not be FIFO; suspension permits reentrancy, so an invariant established before await may no longer hold afterward. Private actor state is not permission to share arbitrary unsafe aliases. | [S5](../profiles/swift.md#source-s5), [D134](#source-d134) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | language | Swift 6 mode checks actor/global-actor isolation and transfers between isolation regions. Sendable and region analysis constrain cross-domain values; unchecked conformance and unsafe/foreign boundaries remain programmer obligations. This protects data access, not security authority or atomicity of a whole async method. | [D134](#source-d134) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | Swift 6 Synchronization.Mutex supplies nonrecursive scoped withLock access, blocking the calling thread. Recursive acquisition has platform-dependent failure/deadlock behavior and no fairness promise. Foundation NSCondition/NSConditionLock additionally supply host waiting/signalling; the inspected no-thread branches are not general multithread synchronization. | [D135](#source-d135), [D136](#source-d136) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | language | Swift 6 language mode statically excludes data races in its checked isolation/transfer subset. @unchecked Sendable, unsafe memory and inadequately modeled foreign access are trust boundaries, not covered merely because an actor appears in the program. Race freedom does not establish higher-level consistency across suspension. | [D134](#source-d134) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | unknown | No composable retryable-memory transaction contract was established. Inspected Mutex/atomics protect individual critical sections/operations, while the discovered swift-stm repository and raw README routes were inaccessible. This is an investigated provider gap, not an ecosystem-wide absence claim. | [D135](#source-d135), [D114](#source-d114) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | platform_api | The inspected Swift Dispatch implementation exposes concurrentPerform(iterations:execute:) through dispatch_apply_current, allowing data-parallel indexed work. This is the host Dispatch API, not an automatically parallel Collection.map; shared results require synchronization and parallelism does not guarantee speedup. | [D137](#source-d137) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | partial | Since Swift 5.7, distributed actor calls can cross nodes through an explicitly selected actor system; remote calls require try/await because transport or serialization may fail. Apple's external Distributed Actors cluster supplies a concrete transport/runtime, with its documented beta/compatibility limits. Language isolation alone supplies no network or durable message delivery. | [D138](#source-d138), [D139](#source-d139) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | unknown | ServiceLifecycle's inspected ServiceGroup starts child services and coordinates shutdown, not a demonstrated configured restart hierarchy. Distributed Actors overview was inspected, but specific supervision routes failed. No supplied restart-tree claim is made from task groups or generic retry. | [D140](#source-d140), [D139](#source-d139) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | unknown | A current complete Swift-provider contract for restart rate, escalation and shutdown was not established. ServiceLifecycle documents orderly shutdown, and distributed supervision documentation/source routes were unavailable; neither establishes the requested conjunction. | [D140](#source-d140), [D139](#source-d139) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | partial | Apple's separately installed Swift Temporal SDK 1.0.0-era README supplies workflow/activity/worker construction for a Temporal server. Durability depends on that service and persistent deployment, not a Task or actor remaining in memory. The inspected SDK requires Swift 6.2+ and documented supported targets; no crash experiment was performed. | [D141](#source-d141), [D142](#source-d142) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | partial | Swift Temporal workflows are reconstructed using recorded history and deterministic command production. Unrecorded time/randomness or incompatible code changes can violate replay; side effects belong behind recorded activity/SDK boundaries. Shared Temporal history rules were inspected, but a Swift-specific patch/version API was not established, so compatible history/code management remains explicit. | [D142](#source-d142), [D143](#source-d143) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | partial | With external Temporal, the service enforces one open workflow for a Workflow ID within a namespace; conflict/reuse policy controls additional starts, while Run IDs can change. This bounds duplicate workflow admission, not exactly-once activity effects, arbitrary repeated requests, or permanent deduplication after permitted reuse. | [D141](#source-d141), [D144](#source-d144) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | platform_api | Apple SwiftData's VersionedSchema and SchemaMigrationPlan provide ordered lightweight/custom persistent-store migrations. The inspected WWDC25 examples transform/deduplicate records between schema versions before opening the new model. This is Apple-platform store migration, not rewriting suspended tasks, arbitrary heap state or live frames; migration code can fail. | [D145](#source-d145) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | Actor safety, orderly shutdown and Temporal retry/history do not establish closure and convergence from a stated corrupted-state set. Targeted Swift primary-source search and these recovery contracts yielded no such proof for a concrete provider. | [D134](#source-d134), [D140](#source-d140), [D143](#source-d143) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | tooling | SwiftPM build-tool commands declare inputs and outputs; the build graph reruns them when inputs change or outputs are missing. Prebuild commands instead run every build. This reconstructs derived build artifacts under accurate dependency declarations, not a distributed snapshot or repair of arbitrary runtime state. | [D146](#source-d146) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | partial | The Swift 5.9 macro mechanism can compute literals during compilation: the book's fourCharacterCode implementation accepts a static four-character ASCII literal and rejects computed-string syntax. This is bounded syntax-specific macro computation, not general constexpr; SE-0359's public build-time-constant design remains returned for revision. | [S12](../profiles/swift.md#source-s12), [D14](#source-d14) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | tooling | The external SwiftGen tool expands Stencil resource templates into Swift source in a configured build phase before normal compilation. It is a concrete source-generation route, not a built-in textual #define facility, and template output still needs ordinary Swift checking. | [D148](#source-d148) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | partial | Swift 5.9 macro expansion offers MacroExpansionContext.makeUniqueName to avoid collisions for generated identifiers. Expansion is otherwise checked in its surrounding context; generating arbitrary names is not a universal automatic binding-hygiene guarantee. Macro authors must use the supplied distinction deliberately. | [D147](#source-d147) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | language | Swift 5.9 freestanding/attached macros use compiler plugins to transform SwiftSyntax trees into generated syntax. Argument/result constraints are checked, then expansion is checked again; the plugin receives syntax, not unrestricted resolved semantic information. Plugin execution and its authority remain separate from type correctness. | [S12](../profiles/swift.md#source-s12), [D147](#source-d147) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | Swift synthesizes eligible Codable implementations from conforming stored properties and CodingKeys, with manual overrides when synthesis is unsuitable. Attached macros also generate members from type syntax, but a generated implementation must still type-check and does not prove semantic laws. | [D153](#source-d153), [S12](../profiles/swift.md#source-s12) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | partial | Foundation's accepted/implemented Expression macro builds a typed, restricted expression representation for later evaluate(input) execution. Inputs/output and supported predicate-expression operators constrain the staged program. This domain-specific facility is not arbitrary multi-stage Swift quotations, nor a guarantee that every Swift expression can be serialized or translated. | [D150](#source-d150) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | partial | Swift macro expansion rejects recursive macro-expansion chains, an enforced structural restriction. It does not bound arbitrary computation inside one plugin invocation, generated tree size or total memory/time. No general per-expression fuel budget was established from the inspected macro contract. | [D147](#source-d147) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | partial | The inspected SwiftPM sandbox implementation restricts writes/network on macOS through sandbox-exec, with explicit exceptions; its base profile allows file reads and process operations. Non-macOS branches return the command unchanged. Thus proposal sandbox language is not a portable denial of all filesystem/network/process authority. | [D149](#source-d149), [D146](#source-d146) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | language | Swift #if/#elseif selects code using -D names, OS/architecture, compiler/language version and canImport conditions before runtime. Inactive bodies are normally still parsed; version conditions provide the documented parsing exception. These conditions do not evaluate arbitrary runtime expressions. | [D6](#source-d6) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | standard_library | Swift 6.2 Mirror exposes reflected type/display style and labeled children/descendants on reflection-enabled builds. CustomReflectable can substitute a custom view, so the mirror is neither an exhaustive private-state authority nor general arbitrary member invocation. | [D151](#source-d151) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | Swift declaration/type attributes carry structured compiler-consumed information, including arguments such as availability and attached-macro roles. Property wrappers and attached macros use attribute syntax. This does not imply arbitrary user-defined runtime annotation classes or universal reflective attribute enumeration. | [D117](#source-d117) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | platform_api | On Apple platforms, imported JavaScriptCore JSContext evaluates runtime JavaScript strings and reports exceptions through its context. The sourceURL parameter is diagnostic, not a sandbox. Host-exposed objects/callbacks determine reachable authority; this is not runtime compilation of arbitrary Swift source. | [D152](#source-d152) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | language | @dynamicMemberLookup routes otherwise unresolved member names through subscript(dynamicMember:), using String or key paths. A string-backed implementation can decide names/results at runtime; existing declared members keep normal lookup. This custom lookup does not mutate the compiled type's stored-member layout. | [D117](#source-d117) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | standard_library | Codable/CodingKey supplies an explicit encoding/decoding shape through typed keys and containers, with eligible synthesis and manual customization. CodingKeys and custom implementations determine representation rather than an unrestricted Mirror dump; conformance alone does not freeze a wire schema or make version changes compatible. | [D153](#source-d153) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | platform_api | Foundation Thread.callStackSymbols exposes a current native stack representation on supported corelibs targets; the inspected implementation returns an empty list on several unsupported platforms. Symbols/frames are a host diagnostic view, not guaranteed full logical async history, optimized local variables or a portable interpreter frame API. | [D133](#source-d133) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | Historical Swift compiler discussion describes editor-placeholder behavior and proposed diagnostics, but did not establish a current typed-hole execution or contextual-feedback contract. Both Swift 6.2 release-header access routes failed; ordinary editor snippets are not sufficient evidence. | [D154](#source-d154) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Foundation FileManager supplies create, copy, move, remove and directory enumeration; FileHandle supplies byte access. The inspected corelibs main snapshot (2026-10-04) delegates authority to host filesystem permissions/sandboxing. Availability and failures are target-specific; possessing a URL does not grant access. | [D155](#source-d155), [D156](#source-d156) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | Foundation Process on supported desktop/server targets launches an executable with arguments/environment and reports launch errors, exit status and termination. It is not a portable permission to spawn on every Swift target (notably restricted Apple app targets); terminating one Process is not a process-tree cleanup contract. | [D158](#source-d158) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | partial | Separately installed Apple SwiftNIO 2 supplies NIOPosix ClientBootstrap, ServerBootstrap and DatagramBootstrap with event-loop/channel pipelines. Transport support follows the package's target/toolchain matrix; this is not a socket facility of the portable Swift standard library, and channel construction does not authorize a network destination. | [D169](#source-d169), [D170](#source-d170) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | partial | FoundationNetworking URLSession is a client on supported targets; it does not provide an HTTP server. Separately installed SwiftNIO HTTP components and third-party Vapor 4 supply server transport/routing. Darwin Foundation and the inspected corelibs/libcurl implementation must not be assumed to have identical protocol, background or policy behavior. | [D165](#source-d165), [D169](#source-d169), [D175](#source-d175) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | standard_library | Foundation JSONSerialization parses/emits JSON and throws for malformed or unsupported input. The inspected implementation accepts finite numeric output, rejects NaN/infinity, and decodes numbers through Int/Decimal/Double-related NSNumber paths; large values can lose precision or fail conversion. This is not arbitrary-precision numeric round-tripping or an application schema validator. | [D159](#source-d159) |
| [F30.database](../detail-features/f30.md#f30database) Database access | third_party | SQLKit supplies a driver-neutral SQLDatabase interface and query builders; GRDB supplies a concrete SQLite toolkit. Both require external packages. A SQLKit dependency is not an installed PostgreSQL/MySQL/SQLite driver, and GRDB's SQLite capability does not establish support for an arbitrary database engine. | [D179](#source-d179), [D180](#source-d180) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | Foundation Date and Calendar/TimeZone represent wall/civil time, while Swift 5.7+ ContinuousClock and SuspendingClock measure durations in their own instant domains. Calendar conversion depends on zone data; ContinuousClock advances during system sleep whereas SuspendingClock excludes it. None is a distributed timestamp agreement protocol. | [D131](#source-d131), [D192](#source-d192), [D200](#source-d200) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | partial | Swift SystemRandomNumberGenerator is automatically seeded and thread-safe but its cryptographic quality follows the target provider. For deterministic simulation, Apple's separately targeted GameplayKit GKMersenneTwisterRandomSource reproduces a sequence from a seed and is explicitly not cryptographically robust. This does not promise a seeded portable standard-library sequence across all Swift targets. | [D193](#source-d193), [D194](#source-d194), [D195](#source-d195) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | partial | Separately installed Apple Swift Crypto provides cryptographic primitives through CryptoKit where available and bundled BoringSSL/XKCP on other supported targets; CryptoExtras has its own bundling boundary. Provider, algorithm and deployment version must be pinned independently. Package availability is not a FIPS validation, key-management policy or approval of every algorithm/default. | [D188](#source-d188) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | partial | Apple's separately installed Swift Configuration composes environment and file providers with typed ConfigReader access. Its concrete example uses an environment override, JSON file and integer fallback; absence can select a default. Parsing/type conversion is not validation of application ranges, cross-field invariants or authority to read arbitrary configuration paths. | [D185](#source-d185) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | partial | Separately installed Apple SwiftLog exposes Logger levels and structured metadata with a chosen LogHandler backend. The API/backend split means that durable delivery, trace propagation, redaction and output encoding are backend/application policies, not guarantees made by a logging call or by the Swift language. | [D186](#source-d186) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | standard_library | Swift 4+ Codable/Encoder/Decoder provides a typed archival protocol and eligible synthesis; Foundation supplies JSON encoding/decoding. CodingKeys and explicit custom implementations define compatibility decisions, not automatic schema evolution. A type's Codable conformance does not promise stable bytes across implementations or accept every old/new representation. | [D153](#source-d153), [D159](#source-d159) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | partial | External first-party SwiftNIO 2 _NIOFileSystem (rolling source inspected 2026-10-04) supplies file-oriented BufferedReader/BufferedWriter, beyond Foundation's byte-handle APIs. read(count) returns at most the requested bytes and treats an underlying short read as EOF. Writes accumulate bytes and flush on reaching capacity; a single append can exceed that threshold. flush() delegates one write, ignores its returned count, then advances/clears the full buffer only on success: this wrapper does not itself repair arbitrary short writes, and failure is not rollback. Explicit flush or withBufferedWriter teardown drains pending bytes; outer withFileHandle scopes separately attempt throwing close on exit, with write failure selecting makeChangesVisible:false only effective for transactional creation. Closing the underlying handle alone does not flush a separately retained writer. This is not a universal text/socket stream, durability or all-provider partial-I/O guarantee. | [D156](#source-d156), [D157](#source-d157), [D203](#source-d203), [D204](#source-d204), [D205](#source-d205), [D206](#source-d206) |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | standard_library | Foundation URL supplies path components, appending/deleting and standardizedFileURL; resolvingSymlinksInPath is a distinct filesystem-sensitive operation. The inspected implementation is target-dependent. Lexical dot removal and even a resolved string do not authorize traversal or prevent a later symlink race; application containment must use the chosen host's access model. | [D161](#source-d161) |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | standard_library | Foundation's URL-based FileManager enumerator provides deep enumeration, optional property prefetch and a continue/stop error callback (nil continues). Encountered symlinks are not followed, avoiding traversal through link cycles; encountered mount points are not descended through. Do not infer sorted sibling order or a permission-error-free complete snapshot; sort/reconcile explicitly when required. | [D163](#source-d163), [D155](#source-d155) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | partial | FileManager's inspected itemReplacementDirectory construction selects a suitable volume, creates a restrictive parent (POSIX 0700) and retries unique child names. This is a temporary-directory mechanism with target-specific behavior, not a universal temporary-file lease. The caller still owns deletion and failure cleanup; process death is not guaranteed cleanup. | [D155](#source-d155) |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | partial | Foundation Data's atomic-write path creates a temporary file in the destination directory or a target-selected replacement directory and renames it; the inspected implementation explicitly has a DOS-filesystem fallback that is not atomic/thread-safe. FileManager replacement is unimplemented on corelibs Windows. Therefore atomic replacement is conditional on API/target/filesystem and is not cross-filesystem or crash-durability certification. | [D160](#source-d160), [D155](#source-d155) |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | platform_api | On macOS, FSEvents exposes coalesced filesystem notifications; MustScanSubDirs requires recursive reconciliation, including dropped-event cases. It is not a portable Swift watcher or a complete event log. A consumer must rescan authoritative filesystem state after overflow/loss and cannot infer individual operations or writer completion from notifications. | [D164](#source-d164) |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | partial | Apple's separately installed ArgumentParser supplies @Argument/@Option/@Flag, ParsableCommand subcommands, validation and parse/parseOrExit-style entry points. Usage errors/help have explicit handling routes; choosing an exiting entry point changes process control. Parsed option types do not validate application-specific constraints unless supplied validation does so. | [D178](#source-d178) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | standard_library | Foundation Process standardInput/Output/Error accepts Pipe or FileHandle on supported targets; the implementation closes child-side pipe handles after launch. Parents must consume output and finish input, handle I/O/launch failure and wait for termination. The API does not promise unlimited buffering, cancellation rollback, or descendant-process cleanup. | [D158](#source-d158), [D156](#source-d156) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | partial | External Apple SwiftNIO 2 supplies ClientBootstrap/ServerBootstrap and stream channels; the inspected ClientBootstrap defaults connectTimeout to ten seconds. Channel writes, flushes, writability and close completion are separate operations. TCP delivers bytes, not application message boundaries; applications must frame partial arrivals and impose read/write deadlines and buffer limits. | [D170](#source-d170), [D198](#source-d198) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | partial | SwiftNIO DatagramBootstrap supplies client/server datagram channels carrying AddressedEnvelope<ByteBuffer>, preserving an explicit peer address and per-message representation. It is an external, target-specific mechanism. The inspected bootstrap did not establish a universal oversized-receive/truncation contract; receive allocator/transport behavior must be qualified before claiming complete datagram delivery. | [D170](#source-d170) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | partial | SwiftNIO SocketAddress.makeAddressResolvingHost is a concrete blocking getaddrinfo route which returns the first usable resolved address or throws and is unavailable on some targets. The inspected API warns against event-loop use. It supplies neither an explicit cancellable lookup nor portable cache/address-priority guarantees; those remain OS/resolver-specific. | [D171](#source-d171) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | standard_library | Foundation URL/URLComponents separates path, query items and percent-encoded components. Decoded queryItems can be encoded by the API; the inspected percentEncodedQueryItems setter traps on invalid encoded characters. Parsing or normalization does not authorize a host, scheme, redirect or file destination; apply explicit application policy separately. | [D162](#source-d162), [D161](#source-d161) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | partial | External Apple NIOSSL uses BoringSSL with configurable certificate verification, trust roots and protocol bounds. Its inspected makeClientConfiguration selects fullVerification/default roots but minimum tlsv1 and no explicit maximum: harden policy for the deployment instead of assuming a modern minimum. This source snapshot is not certification or a guarantee for all Foundation/Swift targets. | [D172](#source-d172), [D188](#source-d188) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | standard_library | Foundation URLSession supplies request tasks and HTTP response status/headers/body on supported targets. The inspected corelibs FoundationNetworking client uses libcurl; Darwin's system Foundation is a different implementation. Choose task/delegate/body handling explicitly and treat transport errors separately from HTTP error status; this does not qualify every protocol extension or background mode. | [D165](#source-d165), [D167](#source-d167) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | third_party | Vapor 4 is a separately installed server with routes and configurable bind/TLS/HTTP behavior. Its default collected request-body limit is 16KB; exceeding a configured collection limit throws 413, while .stream requires explicit chunk draining. Listener availability is not production hardening, authentication, global memory bounds or denial-of-service qualification. | [D175](#source-d175), [D176](#source-d176) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | partial | Swift Server's external AsyncHTTPClient exposes an async response-body sequence with backpressure and collect(upTo:) bounds; Vapor 4 offers request .stream/drain. Full collection is an allocation choice, not streaming. Consumers must cancel/finish body work, handle thrown errors and shut down owned clients; dropping a body is not a documented durable rollback. | [D173](#source-d173), [D176](#source-d176) |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | partial | External AsyncHTTPClient's inspected connection pool has a 60-second idle timeout and an HTTP/1 per-host soft limit of eight, which explicit event-loop requirements can exceed. Body consumption and client shutdown still matter. A pool/cache size is not a hard application concurrency or memory limit, nor an assurance that abandoned responses leave reusable connections. | [D174](#source-d174), [D173](#source-d173) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | partial | URLSessionConfiguration states 60-second request inactivity and seven-day resource defaults, but the inspected corelibs HTTP implementation retains a TODO for resetting the request timer on every transfer. These are not independently qualified connect/header/body/total deadlines across targets. Cancellation is a request, not proof that network work, peer effects or cleanup have finished. | [D166](#source-d166), [D167](#source-d167), [D165](#source-d165) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | partial | URLSession's redirection delegate can replace a request or stop it with nil. Inspected corelibs code caps chains at twenty and changes POST on 301/302, or a 303 request, to GET. Do not infer universal credential stripping or Darwin equivalence: review forwarding and authorize each proposed destination explicitly. | [D167](#source-d167) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | standard_library | FoundationNetworking provides HTTPCookieStorage and session cookie policies; the inspected corelibs store matches host domains and persists eligible unexpired non-session cookies, while ephemeral storage does not persist. Darwin behavior is separately scoped. This is not complete browser SameSite/public-suffix/security-policy qualification, and a cookie jar must not be treated as destination authorization. | [D168](#source-d168), [D166](#source-d166) |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | partial | External Apple NIOWebSocket supplies low-level client/server framing components. Its inspected decoder defaults to a 16KiB maximum frame, buffers each complete frame and checks selected control-frame rules; it does not implement extensions. Frame bounds are not aggregate message bounds: applications still need backpressure, fragmented-message limits and close-handshake policy. | [D177](#source-d177), [D169](#source-d169), [D198](#source-d198) |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | third_party | External CodableCSV (README install example 0.6.7) supplies reader/writer and Codable APIs with configurable delimiters, escaping and encoding; defaults are comma, LF and double-quote escaping. Its Sequence route can crash on malformed input, while throwing readRow supports recovery. Presampling/collection affects memory; application row-shape/schema validation remains necessary. | [D182](#source-d182) |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | standard_library | FoundationXML XMLParser offers delegate-based incremental parsing from InputStream or Data, error reporting and abortParsing. The inspected corelibs source disables external entities by default and exposes never/noNetwork/sameOrigin/always policies. Enabling resolution expands file/network authority; no universal document-size/expansion budget or XML-writing contract is inferred from this parser. | [D191](#source-d191) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | partial | External TOMLKit (README install example 0.5.0) wraps CTOML/toml++ with TOMLTable and Codable encoder/decoder; examples map String/Int/Double and TOMLDateTime/TOMLTime explicitly, with positioned parse errors. README/manifest establish the mechanism but not the precise bundled TOML specification revision. The package version is not a format-version guarantee. | [D183](#source-d183), [D184](#source-d184) |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | platform_api | Apple's Compression framework includes LZFSE and COMPRESSION_ZLIB (raw RFC1951 DEFLATE, not a gzip wrapper), with caller-buffered stream processing, explicit finalization/destruction and OK/END/ERROR states. Decoding can leave trailing input and may not immediately detect truncation. Enforce total expanded bytes/time; a fixed output buffer is not a decompression budget. | [D197](#source-d197), [D202](#source-d202) |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | third_party | External ZIPFoundation reads/writes ZIP and streams chunks. The inspected unzip implementation rejects entry paths outside the destination and defaults symlinksValidWithin to that destination; .rootFS intentionally broadens permission. CRC checking and Progress cancellation do not bound total extracted bytes/files or make extraction transactional; enforce budgets and handle partial output. | [D189](#source-d189), [D190](#source-d190) |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | third_party | External SQLKit exposes SQLDatabase, bound raw queries and query builders across separately selected dialect/driver packages. It supplies an interface, not a database server, universal SQL dialect or installed driver. Bind data values and qualify each provider's connection/error/transaction behavior; SQL construction is not authorization to execute it. | [D179](#source-d179) |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | third_party | External GRDB 7.11.1 binds SQLite (documented minimum 3.20.0), with separately constrained Swift/platform deployment. DatabaseQueue serializes access; DatabasePool supports concurrent reads using WAL in its usual writable configuration. Engine build/extensions, file permissions and busy/concurrency policy remain deployment inputs, not portable language guarantees. | [D180](#source-d180), [D181](#source-d181) |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | third_party | GRDB write/inTransaction wrappers operate on SQLite transactions; provider isolation and concurrency follow Queue/Pool and engine settings. Its documented interrupted explicit INSERT/UPDATE/DELETE transaction rolls back; subsequent accesses inside the wrapper can fail SQLITE_ABORT. This is a specific interruption contract, not a promise that arbitrary Swift task cancellation undoes already committed external effects. | [D180](#source-d180), [D181](#source-d181) |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | Swift 5.7+ ContinuousClock measures elapsed time independently of wall-clock corrections and includes system sleep; SuspendingClock excludes system sleep. Instants are tied to a clock/domain, not interchangeable civil dates or universally comparable cross-machine timestamps. Choosing a monotonic clock does not synchronize processes or guarantee timer wakeup precision. | [D131](#source-d131) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | standard_library | Foundation Calendar offers explicit missing-time matching strategies and first/last repeated-time selection; TimeZone provides named zone IDs and timeZoneDataVersion. Civil-time conversion therefore depends on policy and installed data rather than a unique naive local timestamp. Pin or record the host zone-data version for reproducible historical/future conversions. | [D200](#source-d200), [D201](#source-d201), [D192](#source-d192) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | platform_api | On Apple targets, Security SecRandomCopyBytes with kSecRandomDefault fills a caller-sized buffer with cryptographically secure bytes and returns errSecSuccess or failure; test status before consuming bytes. This is not GameplayKit's seeded PRNG and does not extend a no-failure or identical-provider guarantee to every Swift target. | [D196](#source-d196), [D195](#source-d195) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | partial | External Apple Swift Crypto exposes SHA256/SHA384/SHA512 one-shot and incremental update/finalize APIs; ZIPFoundation separately uses CRC32 for archive integrity. A checksum or unkeyed digest is neither message authentication nor password hashing. Provider/deployment qualification and key-derivation choices remain separate from digest availability. | [D199](#source-d199), [D190](#source-d190), [D188](#source-d188) |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | partial | External Apple Swift Metrics exposes counters, recorders/gauges and timers through a selected backend. Aggregation, histogram/export behavior and delivery are backend-specific. Its guidance rejects dynamically unbounded label/dimension combinations; creating a meter per request can retain unbounded state. Metric availability is not an independent measurement oracle or an application resource bound. | [D187](#source-d187) |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | SwiftPM resolves declared package products and Git version requirements and builds them as part of the toolchain workflow. Package manifests, dependency sources and build tools remain executable inputs; dependency resolution is not permission confinement or reproducibility. | [D207](#source-d207), [D208](#source-d208) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | SwiftPM records top-level resolution in Package.resolved; a dependency's own lockfile does not override the root graph. Normal resolution can update eligible pins. The documented --force-resolved-versions mode requires the recorded resolution or fails, rather than promising that a version requirement alone freezes artifact bytes. | [D208](#source-d208), [D209](#source-d209) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | Xcode can host local Swift packages in an app project or workspace and build them together; the Xcode Cloud route requires the project and resolved dependencies to be checked in. This is a named IDE/build arrangement, not a language module rule or a universal merged dependency universe. | [D212](#source-d212) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | partial | Current Swift driver options remap file paths in debug, coverage and index records and can clear source-info modification times. Reproduction still requires pinned source/dependency bytes, toolchain, SDK, target and build/environment inputs. The historical path-remapping discussion identifies obstacles; neither it nor these flags establishes whole-build byte reproducibility. | [D222](#source-d222), [D214](#source-d214), [D209](#source-d209) |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | SwiftPM registry checksums and signing/fingerprint policies detect mismatches against configured or previously recorded expectations. First contact can be trust-on-first-use; strict versus warning policy matters. Binary targets declare checksums. These mechanisms require trustworthy bootstrap keys/hashes and do not establish absence of vulnerabilities or benign build behavior. | [D210](#source-d210), [D207](#source-d207) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | unknown | Inspected SwiftPM build flags for forced resolution and skipped updates, plus plugin network restrictions. They do not establish a build-wide no-network mode covering every dependency/tool on every host. Gap affects hermetic FORGE builds; next inspect a pinned host sandbox/network-denial contract and its cache-miss behavior, not infer absence from CLI flags. | [D209](#source-d209), [D211](#source-d211) |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | tooling | External Syft catalogs Swift Package.resolved dependencies; Anchore documents Grype matching these through NVD/CPE with CPE matching enabled. Advisory coverage and name/version mapping are bounded by those databases and configuration. A clean result is not a SwiftPM-native security guarantee or proof that every transitive vulnerability is known. | [D213](#source-d213) |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | partial | SwiftPM plugins run separately and on supported platforms are sandboxed against network and arbitrary writes; permitted temporary/cache locations and approved command-plugin writes remain. This is a plugin-specific boundary, not proof that all build dependencies have only declared read inputs or that unsupported platforms provide the same isolation. | [D211](#source-d211), [D209](#source-d209) |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | Swift 6 toolchains include swift format; swift-format accepts JSON style configuration. Formatter version must match supported syntax: an older version cannot necessarily process newer language features. The chosen tool/configuration determines the form, not a language-wide uniquely canonical rendering. | [D217](#source-d217) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | tooling | swift-format lint reports configured style violations; --strict makes warnings affect success status. Its documented ignore-unparsable-files option can omit files. This is a concrete non-type style checker, not an exhaustive correctness or security analyzer. | [D217](#source-d217) |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | Swift Testing supplies @Test discovery, assertions and parameterized tests through Swift 6-era toolchains and Xcode 16 integration, with parallel execution by default. Its support table distinguishes stable platforms from automated-build-only targets; framework availability does not qualify every deployment or make tests independent of their oracle. | [D221](#source-d221) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | third_party | External SwiftCheck provides forAll generators and shrinking of failing cases. Preconditions can discard generated inputs, and effective coverage depends on supplied generators and shrinkers. Its README example dependency version is historical guidance, not evidence that every current Swift target or datatype is automatically supported. | [D219](#source-d219) |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | tooling | OSS-Fuzz documents a Swift byte-input harness using its Swift builder and libFuzzer, with sanitizer configurations. This is an external feedback-driven fuzzing workflow, not ordinary random unit testing or a bundled language guarantee; the selected harness, supported engine and host build delimit coverage. | [D218](#source-d218) |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | tooling | LLDB provides Swift breakpoints, execution control, variable inspection and expression evaluation. The documentation requires a debugger compatible with the compiler/toolchain; expression evaluation can execute code and is not read-only authority. Debug support on one toolchain does not qualify every Swift target. | [D215](#source-d215) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | tooling | On Apple development hosts, Xcode Instruments profiles time, allocations and other resource behavior. Sampling/instrumentation configuration and target availability delimit observations; measured profiles are workload evidence, not a language complexity guarantee or an execution result from this review. | [D220](#source-d220) |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | SourceKit-LSP supplies completion, navigation and diagnostics using SwiftPM or compilation database context. Its README warns that global indexes/modules are not automatically rebuilt by default; experimental background indexing is separately configured. Cross-file answers therefore depend on build/index freshness rather than universal completeness. | [D216](#source-d216), [D238](#source-d238) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | tooling | SwiftDiagnostics represents diagnostics with a MessageID, syntax node, absolute position, notes and fix-its; SourceLocationConverter supplies source locations. These are structured, snapshot-relative API records, not permanently stable codes or offsets across arbitrary edits/toolchain versions. Driver serialization flags are a separate transport option. | [D224](#source-d224), [D222](#source-d222) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | The documented driver incremental mode uses cross-file dependency analysis and swiftdeps records to decide affected compilations. It can discover further work during a build; records are opaque and version-sensitive, and whole-module mode has different granularity. Reuse is a compiler/build mechanism, not a promise that any unchanged file avoids all work. | [D223](#source-d223), [D222](#source-d222) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | The Swift REPL is integrated with LLDB and supports interactive declarations and expressions. Compiler/debugger compatibility and a supported execution host are required. This interactive workflow does not imply an AST-only interpreter: the inspected immediate-execution implementation uses a JIT. | [D215](#source-d215), [D230](#source-d230) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | The Swift compiler lowers checked source through SIL and LLVM IR to target machine code. The documented static Linux SDK is a concrete ahead-of-time deployment route. Target SDK/toolchain compatibility and dependencies must be satisfied; native output alone does not certify application behavior or all target combinations. | [D100](#source-d100), [D225](#source-d225) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | tooling | The inspected compiler Immediate.cpp creates SwiftJIT, loads runtime/import libraries, materializes code and runs main for immediate execution. That is a host/toolchain facility, not a requirement that deployed Swift binaries JIT; its lazy AST path has additional host restrictions and setup can fail. | [D230](#source-d230) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | tooling | Swift's Wasm SDK emits WebAssembly for execution by a Wasm runtime; WasmKit is a concrete bundled CLI route on documented hosts. This is a defined target/runtime boundary, not a claim that SIL is a portable shipped bytecode VM or that every Wasm feature is implemented by WasmKit. | [D227](#source-d227), [D228](#source-d228) |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | tooling | The Swift 6.4 guide requires an exactly matching Wasm SDK and toolchain, provides a WASI build/run route and distinguishes standard Swift from experimental Embedded Swift. Cross-compilation from Windows is not supported by that guide. Host imports and runtime feature support remain separate deployment constraints. | [D227](#source-d227), [D228](#source-d228) |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | tooling | Swift's static Linux SDK and Wasm SDK document cross-target compilation with matching SDK/toolchain versions and target selection. Their host restrictions differ. Producing a binary for another platform is not evidence that it was executed, passed tests or met that platform's deployment requirements. | [D225](#source-d225), [D227](#source-d227) |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | tooling | The static Linux SDK documents binaries including libc that depend on Linux system calls rather than separately installed Swift runtime libraries. Every linked dependency must support static linking; dynamic-only dependencies invalidate this route. This is Linux/SDK-specific, not a universal static deployment promise. | [D225](#source-d225) |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | tooling | Swift 6.3's implemented @c export can expose eligible Swift functions through generated C headers for linkage into a host application. This is a concrete native-call embedding route, with C-signature restrictions and linked runtime/dependency requirements; it is not an embedded general Swift compiler API. | [D226](#source-d226), [D225](#source-d225) |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | language | Implemented Swift 6.3 SE-0495 supplies @c functions with a C calling convention and C-compatible signatures, plus C-compatible integer enums. It does not make arbitrary Swift types or the whole Swift ABI C-compatible; exported signature changes affect the host contract. | [D226](#source-d226) |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | partial | External Apple MLX Swift's metalKernel builds GPU kernels from Metal source plus explicit input/output shapes, dtypes and launch dimensions. Its non-Metal implementation traps. This is a concrete platform/library kernel interface, not compilation of unrestricted Swift functions for every GPU. | [D231](#source-d231) |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | tooling | WasmKit interprets WebAssembly using its internal register-machine representation without native code generation, and can run Swift-produced Wasm. This is an IR-target interpreter route. It is distinct from Swift's native immediate-execution path, which the inspected compiler implements with a JIT. | [D229](#source-d229), [D227](#source-d227), [D230](#source-d230) |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | partial | SourceKit-LSP implements semantic rename/refactoring from compiler/index information, checks old names and can fall back to local edits. This resolves the earlier syntax-only evidence gap. It does not establish whole-project semantic validation before acceptance: stale or unavailable occurrences can be skipped rather than making the edit set fail atomically. | [D232](#source-d232), [D233](#source-d233) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | unknown | Inspected SourceKit-LSP rename aggregates unversioned WorkspaceEdit.changes; the refactoring-action documentation does not establish atomic application conditional on one expected workspace state. Client behavior is an unreviewed part of the contract. Next inspect a named client's admission/apply implementation and stale-version plus partial-write tests before using it as a FORGE transaction oracle. | [D232](#source-d232), [D233](#source-d233) |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | partial | SourceKit-LSP uses compiler USRs to associate declarations and references across files/languages, rather than only display names. The inspected rename path still needs current indexes and old-name checks. It does not establish persistent identity through arbitrary signature/name changes; clients must re-resolve identity when those assumptions change. | [D232](#source-d232) |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | unknown | Apple documents agent access to Xcode projects and SourceKit-LSP documents index-based navigation, but these inspected routes do not establish a bounded relevant-context query with explicit completeness/truncation semantics. Next inspect a concrete Xcode MCP tool schema and overflow behavior; otherwise M1E cannot compare equal context budgets or distinguish missing facts from complete answers. | [D234](#source-d234), [D216](#source-d216) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | partial | Xcode agent configuration exposes user-controlled command/tool permissions and allow/deny choices. That separates a proposed action from some configured execution permissions, but is provider policy rather than a non-bypassable language or publication gate; configuration and host privileges remain trusted inputs. | [D235](#source-d235) |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | partial | Xcode's test workflow produces result bundles and supports rerunning tests under recorded build settings. Keeping source, toolchain and invocation permits a bounded replay workflow, but the inspected contract does not automatically bind each proposed edit to a tamper-evident evidence bundle or guarantee identical environmental effects. | [D236](#source-d236) |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | partial | SourceKit-LSP can cancel text-document requests after edits/close, and rename checks indexed old names against current snapshots. These are concrete stale-work defenses, but mismatching occurrences may be skipped and global indexing is separately managed; they do not reject every stale multi-file proposal as one unit. | [D238](#source-d238), [D232](#source-d232), [D216](#source-d216) |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | tooling | Xcode's mcpbridge exposes project tools to multiple external agent clients using MCP. This is a client-facing tool contract, not proof that model responses, context selection or approval policies are interchangeable; host/tool versions and enabled capabilities remain part of the experiment. | [D234](#source-d234) |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | unknown | SwiftEval measures generated-code correctness under specified Swift/macOS tasks and sampling, but the inspected study does not establish measured agent-task cost alongside correctness. Xcode agent documentation is not a controlled evaluation. Next add matched context/tool/time accounting to an M1E task comparison; no productivity claim follows from benchmark pass rates alone. | [D237](#source-d237), [D235](#source-d235) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | Inspected SourceKit-LSP build/index refresh and restart/configuration routes, then sought a primary crash-recovery test witness; no tested bounded interruption/corruption model was established. This is an evidence gap, not absence of recovery. Next bind a concrete restart/index-corruption test and independent fresh-build oracle before claiming bounded recovery for FORGE. | [D216](#source-d216), [D238](#source-d238) |

## Source D2

[Swift recursive enumeration evaluation](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Enumerations.md)

Inspected: Recursive ArithmeticExpression evaluator calls itself on child expressions.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D3

[Swift6.2 InlineArray release contract](https://www.swift.org/blog/swift-6.2-released/)

Inspected: Fixed-size InlineArray with inline element storage and size-in-type syntax.

Limits: Feature scoped specifically to Swift6.2+; release documentation, not target/runtime measurement.

## Source D1

[Swift collection types](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/CollectionTypes.md)

Inspected: Generic Array/Set/Dictionary, mutation, bounds and repetition initializer.

Limits: Selected documentary review; no execution or benchmark.

## Source D4

[Swift book compatibility scope](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/GuidedTour/Compatibility.md)

Inspected: Book-declared Swift 6.4 and compiler language modes.

Limits: Swift book main snapshot inspected 2026-10-03; Compatibility declares Swift 6.4. Selected documentary sections, not a released/installed toolchain qualification.

## Source D5

[Swift declaration and initialization rules](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/Declarations.md)

Inspected: Code Blocks; Constant Declaration; Variable Declaration, including branch-sensitive definite initialization and mutable class referents.

Limits: Swift book main snapshot inspected 2026-10-03; Compatibility declares Swift 6.4. Selected documentary sections, not a released/installed toolchain qualification.

## Source D6

[Swift structured statement grammar](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/Statements.md)

Inspected: Statement/loop grammars; for-in iterator algorithm; while/repeat timing; labels; five control transfers; return/defer/do scope.

Limits: Swift book main snapshot inspected 2026-10-03; Compatibility declares Swift 6.4. Selected documentary sections, not a released/installed toolchain qualification. The continue section contains a residual C-style-for sentence; it is not used to infer a current loop form.

## Source D7

[Swift expressions and conditional values](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/Expressions.md)

Inspected: Assignment Operator; ternary; Self Expression shadowing; Conditional Expression contexts, exhaustive branches and type checking.

Limits: Swift book main snapshot inspected 2026-10-03; Compatibility declares Swift 6.4. Selected documentary sections, not a released/installed toolchain qualification.

## Source D8

[Swift standard operator evaluation](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/BasicOperators.md)

Inspected: Nil coalescing; closed/half-open ranges; short-circuit Boolean operators.

Limits: Swift book main snapshot inspected 2026-10-03; Compatibility declares Swift 6.4. Selected documentary sections, not a released/installed toolchain qualification.

## Source D9

[Swift named and nested functions](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Functions.md)

Inspected: Defining and Calling Functions; function-valued results; Nested Functions.

Limits: Swift book main snapshot inspected 2026-10-03; Compatibility declares Swift 6.4. Selected documentary sections, not a released/installed toolchain qualification.

## Source D10

[Swift loop and transfer guide](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/ControlFlow.md)

Inspected: For-In Loops including constant iteration binding, range endpoints and stride; while forms; Continue/Break; labeled game-loop control.

Limits: Swift book main snapshot inspected 2026-10-03; Compatibility declares Swift 6.4. Selected documentary sections, not a released/installed toolchain qualification.

## Source D11

[Swift task-local values SE-0311](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0311-task-locals.md)

Inspected: Implemented Swift 5.5 status; @TaskLocal and withValue binding/lookup/restoration, child versus detached inheritance, synchronous fallback and dynamic-scope implementation discussion.

Limits: Implemented proposal record, including historical API spellings; explicit concurrency-library lookup, not ordinary identifier dynamic scope or a measured cost.

## Source D12

[Swift optional-binding shadowing SE-0345](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0345-if-let-shorthand.md)

Inspected: Implemented Swift 5.7 status; shorthand initializer synthesis; if/guard/while let/var shadowing; identifier-only restriction.

Limits: Implemented syntax record; rejected future extensions are not counted.

## Source D13

[Swift isolated default arguments SE-0411](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0411-isolated-default-values.md)

Inspected: Implemented Swift 5.10 status and IsolatedDefaultValues flag; argument-evaluation ordering before/after actor hop.

Limits: Proposal-specified mode boundary, not proof every deployment enabled it or a total order for every operator.

## Source D14

[Swift build-time constants SE-0359 status](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0359-build-time-constant-values.md)

Inspected: Status returned for revision; introduction, proposed compile-time constraint and underscored _const implementation note.

Limits: Proposal is not accepted public @const syntax; compiler-main implementation mention is not stable-language support.

## Source D15

[Swift runtime assertions and preconditions](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/TheBasics.md)

Inspected: Assertions and Preconditions; debug/production behavior; -Ounchecked precondition omission.

Limits: Swift book main snapshot inspected 2026-10-03; Compatibility declares Swift 6.4. Selected documentary sections, not a released/installed toolchain qualification. Runtime assumptions are not induction or termination proofs.

## Source D16

[Swift tail-call design and ABI discussion](https://forums.swift.org/t/pitch-syntactic-tail-calls-stc/69921)

Inspected: 2024-02-08 pitch and Joe Groff replies on explicit tail-call intent, calling convention, argument areas and ownership cleanup.

Limits: Historical primary design discussion, not adopted syntax, current universal absence evidence or an executed optimizer audit.

## Source D17

[Swift result-builder assignment transformation SE-0289](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0289-result-builders.md)

Inspected: Implemented Swift 5.4 status; Expression statements and Assignments; for-in aggregation and transfer restrictions.

Limits: Assignment returns () in the documented transformation; builder-produced aggregate values are not break-with-value syntax.

## Source D18

[Swift pattern reference](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/Patterns.md)

Inspected: Value-binding, tuple, enumeration-case, optional, type-casting and expression patterns; ~= customization.

Limits: Rolling book main inspected 2026-10-03; book declares Swift 6.4, not an installed toolchain qualification.

## Source D19

[Swift structures and value copying](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/ClassesAndStructures.md)

Inspected: Definition Syntax; Structures and Enumerations Are Value Types; copy then mutate Resolution; Classes Are Reference Types.

Limits: Rolling book main; semantic products and copies, not a portable binary-layout or deep-copy guarantee.

## Source D20

[Swift SE-0453 InlineArray](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0453-vector.md)

Inspected: Implemented Swift 6.2 status; introduction, proposed solution and initial detailed design; deployment considerations.

Limits: Implemented-version marker and selected design clauses, not independent deployment or every proposal detail qualification.

## Source D21

[Swift 6.2 Array storage and repetition](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/Array.swift)

Inspected: Array documentation on growth, copy-on-write and class elements; init(repeating:count:) documentation and implementation.

Limits: Fixed Swift 6.2 release source; source-level behavior, not measured capacity, peak memory or allocation-failure recovery.

## Source D22

[Swift 6.2 Collection indexing and iteration](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/Collection.swift)

Inspected: IndexingIterator state/next; Collection indexing and mutation-validity documentation.

Limits: Fixed Swift 6.2 source; individual collection mutation contracts still control validity.

## Source D23

[Swift ArraySlice storage retention](https://raw.githubusercontent.com/swiftlang/swift/main/stdlib/public/core/ArraySlice.swift)

Inspected: Initial ArraySlice documentation through index preservation and shared storage; copy-on-write mutation implementation.

Limits: Rolling implementation main inspected 2026-10-03; attempted 6.2 tag and documentation routes were inaccessible. Not silently pinned to 6.2.

## Source D24

[Swift sorting contracts and implementation](https://raw.githubusercontent.com/swiftlang/swift/main/stdlib/public/core/Sort.swift)

Inspected: sorted/sort documentation and implementations, strict-weak-order and throwing comparator rules; stable sort buffer allocation.

Limits: Rolling implementation main; exact algorithm and temporary storage are source observations, not portable peak-memory or installed-runtime promises.

## Source D25

[Swift Collections 1.2.1 inventory](https://raw.githubusercontent.com/apple/swift-collections/1.2.1/README.md)

Inspected: Named Deque, Heap, OrderedDictionary and tree-based hashed collections; public API and Swift compatibility scope.

Limits: Separate first-party package, not the standard library. Inventory establishes named representations, not every operation or failure contract.

## Source D26

[Swift Algorithms 1.2.1 distribution](https://raw.githubusercontent.com/apple/swift-algorithms/1.2.1/README.md)

Inspected: Package identity, dependency boundary and stability guidance.

Limits: Separate first-party package, not standard-library syntax or automatically available APIs.

## Source D27

[Swift Collections 1.2.1 Deque](https://raw.githubusercontent.com/apple/swift-collections/1.2.1/Sources/DequeModule/Deque.swift)

Inspected: Circular-buffer representation; append/prepend/pop ends; value semantics and copy-on-write; capacity and unsafe-access distinctions.

Limits: Version-tagged source documentation; no executed growth, allocation or failure measurements.

## Source D28

[Swift Collections ordered dictionary introduction](https://www.swift.org/blog/swift-collections/)

Inspected: OrderedDictionary insertion ordering, lookup and iteration examples.

Limits: Historical 2021 primary introduction, paired with 1.2.1 inventory; not a current ABI or detailed mutation-failure contract.

## Source D29

[Swift Algorithms 1.2.1 partition guide](https://raw.githubusercontent.com/apple/swift-algorithms/1.2.1/Guides/Partition.md)

Inspected: partitioned, stablePartition and partitioningIndex; predicate ordering, random-access and other collection complexity.

Limits: Versioned guide, not executed membership or duplicate-boundary validation.

## Source D30

[Swift Algorithms 1.2.1 min/max selection guide](https://raw.githubusercontent.com/apple/swift-algorithms/1.2.1/Guides/MinMax.md)

Inspected: min/max count variants; stable output, complexity and full-sort fallback threshold.

Limits: Top-k availability is conditional; does not promise avoiding a full sort for every k. Invalid-count and allocation-failure behavior unqualified.

## Source D31

[Swift Algorithms 1.2.1 uniqueness guide](https://raw.githubusercontent.com/apple/swift-algorithms/1.2.1/Guides/Unique.md)

Inspected: Eager and lazy global uniqueness; uniqueness keys and stated complexity.

Limits: O(1) lazy construction is not O(1) total traversal space or cost.

## Source D32

[Swift Algorithms 1.2.1 uniqueness implementation](https://raw.githubusercontent.com/apple/swift-algorithms/1.2.1/Sources/Algorithms/Unique.swift)

Inspected: Iterator seen Set, first-survivor traversal, eager key-based uniqueness.

Limits: Versioned source observations; hashing costs and user callback effects are not bounded by element count alone.

## Source D33

[Swift collection search and partition](https://raw.githubusercontent.com/swiftlang/swift/main/stdlib/public/core/CollectionAlgorithms.swift)

Inspected: firstIndex(of:/where:) contracts; generic and bidirectional partition(by:) documentation and swapping implementation.

Limits: Rolling implementation main; no universal zero-allocation or rollback guarantee for arbitrary collections.

## Source D34

[Swift Dictionary hashing and validity](https://raw.githubusercontent.com/swiftlang/swift/main/stdlib/public/core/Dictionary.swift)

Inspected: Native open addressing and Cocoa representation; index age/mutation notes; key equality and hashing documentation.

Limits: Rolling implementation main; invalidation checks do not constitute universal stale-index detection.

## Source D35

[Swift strings and Unicode views](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/StringsAndCharacters.md)

Inspected: Interpolation; extended grapheme clusters; counting/index bounds; Substring storage; UTF-8/UTF-16/scalar views.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Book scope is declared Swift 6.4; deployed Unicode data revision not established.

## Source D36

[Swift 6.2 String construction and joining](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/String.swift)

Inspected: Canonical-equivalence comparison; grapheme collection; decoding/validating initializers; joined implementation.

Limits: Fixed Swift 6.2 release source; documentary contract/implementation only, no execution.

## Source D37

[Corelibs NSString text services](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/NSString.swift)

Inspected: UTF-16 length; comparison/locale; range search; encoding availability/lossy conversion; four normalization forms; component splitting; format initialization.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Corelibs Foundation/CoreFoundation provider, not every Apple deployment; Unicode/ICU data version unqualified.

## Source D38

[Swift bitwise and overflow operators](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/AdvancedOperators.md)

Inspected: Bitwise operators; signed two's-complement right shift; trapping default arithmetic and &+ / &- / &*.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Book declared 6.4; smart-shift edge counts cross-checked against D39.

## Source D39

[Swift 6.2 integer contracts](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/Integers.swift)

Inspected: BinaryInteger smart shifts and overshifts; FixedWidthInteger overflow-result tuples; byte-order conversion; radix formatting.

Limits: Fixed Swift 6.2 release source; documentary contract/implementation only, no execution.

## Source D40

[Swift SE-0350 Regex type and effects](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0350-regex-type-overview.md)

Inspected: Implemented Swift 5.7; typed captures, throwing runtime construction; backtracking and observable transform effects; ICU comparison.

Limits: Implemented proposal record, not a universal complexity bound or every sibling proposal's feature inventory.

## Source D41

[Swift SE-0349 unaligned raw loads](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0349-unaligned-loads-and-stores.md)

Inspected: Implemented Swift 5.7; loadUnaligned and storeBytes, POD/layout restrictions and buffer/pointer distinctions.

Limits: Low-level library operations, not a wire-format schema or proof of caller lifetime/length correctness.

## Source D42

[Apple NSString format specifiers](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/Articles/formatSpecifiers.html)

Inspected: printf-style contract, positional/type/length specifiers and system-encoding %s warning.

Limits: Archived Apple Foundation contract paired with rolling corelibs implementation; not typed-format static checking.

## Source D43

[Swift 6.2 integer parsing](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/IntegerParsing.swift)

Inspected: ASCII sign/digits; radix 2...36 precondition; malformed/out-of-range nil; overflow-checked accumulation.

Limits: Fixed Swift 6.2 release source; documentary contract/implementation only, no execution.

## Source D44

[Swift 6.2 floating types and text](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/FloatingPointTypes.swift.gyb)

Inspected: IEEE builtin representation; Float16/Float80 target guards; finite description round-trip and NaN/inf strings; exact integer-conversion boundary.

Limits: Fixed Swift 6.2 release source; documentary contract/implementation only, no execution. Generator source inspected, never executed; description is not a NaN-payload serialization.

## Source D45

[Foundation Data Base64 implementation](https://raw.githubusercontent.com/swiftlang/swift-foundation/main/Sources/FoundationEssentials/Data/Data+Base64.swift)

Inspected: Public encoding/decoding options and failable initializers; unknown-character option; padding and URL-alphabet preview availability.

Limits: Rolling source; FoundationPreview 6.3/6.5 options are not backported or treated as stable deployment support. Full canonical pad-bit validation not established.

## Source D46

[Swift SE-0425 128-bit integer types](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0425-int128.md)

Inspected: Implemented Swift 6.0; Int128/UInt128 protocol conformances, target layout/runtime support and default Codable errors.

Limits: Implemented standard-library types; source names do not guarantee old-target deployment, atomicity or codec support.

## Source D47

[Swift Numerics distribution and inventory](https://raw.githubusercontent.com/apple/swift-numerics/main/README.md)

Inspected: Separate first-party package; public API boundary; RealModule/ComplexModule; unreleased IntegerUtilities and future expansion.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. An inventory is not proof of rational/statistical APIs or package adoption.

## Source D48

[Swift Numerics IntegerUtilities saturation](https://raw.githubusercontent.com/apple/swift-numerics/main/Sources/IntegerUtilities/README.md)

Inspected: Unreleased-main warning; named saturating add/subtract/negate/multiply/shift operations and endpoint clamping distinction.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Explicitly not stabilized/released in a tag; first-party external package, not stdlib.

## Source D49

[attaswift BigInt representation and arithmetic](https://raw.githubusercontent.com/attaswift/BigInt/master/README.md)

Inspected: Arbitrary-width BigInt/BigUInt, array/COW representation, arithmetic algorithms, radix conversion and zero-divisor/unsigned-underflow traps.

Limits: Rolling master with 5.4.0 integration guidance; two tag routes failed, so this is not asserted to be the 5.4.0 release. Historical examples not executed or recommended for cryptography.

## Source D50

[Foundation Decimal representation](https://raw.githubusercontent.com/swiftlang/swift-foundation/main/Sources/FoundationEssentials/Decimal/Decimal.swift)

Inspected: Base-ten type; 128-bit mantissa, signed 8-bit exponent; rounding modes and calculation-error enumeration.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Implementation representation, not IEEE decimal128 or unlimited precision.

## Source D51

[Corelibs NSDecimal arithmetic](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/Decimal.swift)

Inspected: NSDecimalAdd/Subtract/Multiply/Divide/Round signatures with rounding mode and calculation-error results.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. FoundationEssentials forwarding, not an arithmetic execution or default-operator error-handling qualification.

## Source D52

[Swift Numerics complex contract](https://raw.githubusercontent.com/apple/swift-numerics/main/Sources/ComplexModule/README.md)

Inspected: Generic Complex arithmetic, elementary functions, mixed-operation limits and single exceptional-value interpretation.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Separate first-party package; tagged README fetch failed; not universal C complex exceptional semantics.

## Source D53

[Swift Numerics real math contract](https://raw.githubusercontent.com/apple/swift-numerics/main/Sources/RealModule/README.md)

Inspected: ElementaryFunctions/RealFunctions API families and separate-module origin.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Accepted design was not incorporated into the standard library; no universal ulp bound inferred.

## Source D54

[Swift Numerics elementary functions](https://raw.githubusercontent.com/apple/swift-numerics/main/Sources/RealModule/ElementaryFunctions.swift)

Inspected: expMinusOne cancellation rationale; trigonometric functions, log and log(onePlus:) declarations.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Protocol descriptions do not establish a platform libm error bound.

## Source D55

[Swift Numerics Double implementation](https://raw.githubusercontent.com/apple/swift-numerics/main/Sources/RealModule/Double+Real.swift)

Inspected: libm forwarding; Double-exponent pow rejects negative bases and zero-to-zero; integer-exponent alternative and target hypot workaround.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. Backend/domain distinctions, not measured accuracy.

## Source D56

[Swift SE-0229 SIMD vectors](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0229-simd.md)

Inspected: Implemented Swift 5.0; SIMD2/3/4/8/16/32/64, scalar/storage protocols, lane comparisons/masks and sequence-size preconditions.

Limits: Implemented design record; hardware vectorization and every later scalar conformance require target/version qualification.

## Source D57

[Swift language book: Closures](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Closures.md)

Inspected: Rolling book-main: closure expressions; makeIncrementer capture/alias witness; escaping storage, self cycles and trailing-closure label rules.

Limits: Language guide, not allocation counts, race safety or once-invocation proof.

## Source D58

[Swift SE-0302 Sendable closures](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0302-concurrent-value-and-concurrent-closures.md)

Inspected: Implemented Swift 5.5 design: @Sendable function type, by-value/Sendable captures, mutable-local rejection and inference.

Limits: Concurrency checking depends on language mode and later evolution; no implicit locking.

## Source D59

[Swift SE-0300 continuations](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0300-continuation.md)

Inspected: Implemented Swift 5.5: current async task continuation, immediate operation, executor rescheduling; exactly-one resumption obligation; checked duplicate trap and missing-resume warning/leak.

Limits: Design contract, not multi-shot call/cc or automatic cancellation of wrapped callbacks.

## Source D60

[Swift 6.2 Sequence and IteratorProtocol](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/Sequence.swift)

Inspected: Fixed swift-6.2-RELEASE: IteratorProtocol.next exhaustion/copy rule; Sequence map and filter sequential loops, array allocation and throwing callbacks.

Limits: Single-pass sequence contract; no resource-close protocol or universal repeatability.

## Source D61

[Swift 6.2 lazy mapping](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/Map.swift)

Inspected: Fixed swift-6.2-RELEASE: LazyMapSequence stored transform/base, iterator next, collection subscript; map-map specialization composes closures over original base.

Limits: No memoization or whole-program zero-allocation guarantee.

## Source D62

[Swift 6.2 lazy filtering](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/Filter.swift)

Inspected: Fixed swift-6.2-RELEASE: iterator predicate loop, collection index search; no buffering storage; filter-filter specialization combines predicates with short-circuit AND.

Limits: Repeated traversal/indexing can repeat predicates; sparse collection traversal cost differs.

## Source D63

[Swift SE-0298 AsyncSequence](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0298-asyncsequence.md)

Inspected: Implemented Swift 5.5: AsyncIteratorProtocol async throwing next, loop lowering; cancellation checks/deinit cleanup; final revision removes cancel requirement.

Limits: Historical implemented protocol design; no implicit break-to-task-cancel promise.

## Source D64

[Swift SE-0314 AsyncStream](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0314-async-stream.md)

Inspected: Implemented Swift 5.5: continuation yield/finish, buffering and dropping, iterator suspension, onTermination, backpressure limitations.

Limits: Producer yield is non-suspending; default buffering can grow; termination is not a generic iterator-close guarantee.

## Source D65

[Swift SE-0393 parameter packs](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0393-parameter-packs.md)

Inspected: Implemented Swift 5.9: type/value parameter packs, repeat-each expansion and function argument positions; tuple distinction/future directions.

Limits: Generic pack syntax is not arbitrary runtime-array splatting.

## Source D66

[Swift 6.2 reductions](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/SequenceAlgorithms.swift)

Inspected: Fixed swift-6.2-RELEASE: reduce and reduce(into:) docs and bodies; sequential accumulator, empty initial value, rethrows and linear traversal.

Limits: No parallel reassociation contract; accumulator allocation/callback costs remain user-dependent.

## Source D67

[Swift at-most-once callable pitch](https://forums.swift.org/t/pitch-introduce-a-way-to-annotate-functions-that-are-called-at-most-once/89088)

Inspected: August 2026 author pitch and discussion: @called(once), zero-or-one distinction, module/ABI/deployment questions.

Limits: Pitch evidence only; no accepted/released implementation or runtime qualification established.

## Source D68

[Swift compiler discussion: consuming closure parameters](https://forums.swift.org/t/escaping-consuming-functions/69807)

Inspected: February 2024 compiler-author clarification: consuming changes parameter ownership convention, not multiply-invocable copyable closure type.

Limits: Historical primary clarification; unchecked forum constructions are not adopted capability evidence.

## Source D69

[Swift SE-0474 yielding accessors](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0474-yielding-accessors.md)

Inspected: Accepted proposal header and introduction: partially available on main with CoroutineAccessors; yielding borrow/mutate lends access then resumes.

Limits: Accessor coroutine scope, not established released general yield-based sequence generators.

## Source D70

[Swift SE-0399 tuple pack expansion](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0399-tuple-of-value-pack-expansion.md)

Inspected: Implemented Swift 5.9: abstract tuple containing one unlabeled pack, repetition expansion, once-evaluated base; explicit concrete/mixed/labeled tuple exclusions.

Limits: Concrete tuple and array expansions remain outside this proposal; implementation-history flag text is not a current deployment certification.

## Source D71

[Swift initialization and failure](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Initialization.md)

Inspected: Two-phase initialization safety checks; designated/convenience delegation; init? and propagated initialization failure.

Limits: Rolling book-main, declared Swift 6.4; no executed initializer or external-effect rollback guarantee.

## Source D72

[Swift extension boundaries](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Extensions.md)

Inspected: Extension capability list; adding functionality to imported types; cannot override existing functionality.

Limits: Rolling book-main, declared Swift 6.4. Storage restrictions also read in existing D5; no Objective-C category equivalence inferred.

## Source D73

[Swift type metadata and generic witnesses](https://raw.githubusercontent.com/swiftlang/swift/main/docs/ABI/TypeMetadata.rst)

Inspected: Class vtable description; generic argument vector carries metadata and protocol witness-table references.

Limits: Compiler-main implementation/design snapshot inspected 2026-10-03, not a portable plugin ABI or a promise of fixed offsets.

## Source D74

[SE-0364 retroactive conformance warning](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0364-retroactive-conformance-warning.md)

Inspected: Implemented Swift 6.0; global uniqueness assumption, duplicate-conformance failure scenario, @retroactive acknowledgement and same-package exception.

Limits: Implemented proposal is separate from blanket runtime coherence. Warning suppression does not resolve conflicting definitions.

## Source D75

[Swift opaque and boxed protocol types](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/OpaqueTypes.md)

Inspected: Opaque result same-concrete-type requirement; any-Protocol heterogeneous boxes versus some-Protocol identity; protocol-surface use and casts.

Limits: Rolling book-main, declared Swift 6.4; selected semantics, no universal box-allocation count or stable binary representation.

## Source D76

[Swift inheritance and overrides](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Inheritance.md)

Inspected: Subclassing; checked override and super access; final prevention.

Limits: Rolling book-main, declared Swift 6.4; source compatibility does not prove behavioral substitutability.

## Source D77

[Swift receiver methods](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Methods.md)

Inspected: Instance methods/self; mutating value receivers and immutable-receiver rejection; static versus class type methods.

Limits: Rolling book-main, declared Swift 6.4; no inferred optimizer dispatch cost.

## Source D78

[Swift user subscripts](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Subscripts.md)

Inspected: Read/write and read-only syntax, overloads/multiple indices; Matrix index validation/assertions.

Limits: Rolling book-main, declared Swift 6.4; example validation is not an unconditional safety contract for all custom subscripts.

## Source D79

[Swift library evolution model](https://www.swift.org/blog/library-evolution/)

Inspected: Swift 5.0 Apple ABI / Swift 5.1 module stability; opt-in evolution, resilient/non-resilient edits, @frozen/@inlinable, platform scope, witness dispatch thunks.

Limits: Official 2020 model, not a newly certified 2026 platform matrix. Binary framework evolution is narrower than version-negotiated plugin lifecycle or live replacement.

## Source D80

[Foundation executable bundle loading](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/Bundle.swift)

Inspected: load, isLoaded, preflight, loadAndReturnError and unsupported non-Darwin unload; classNamed/principalClass limitations.

Limits: Rolling corelibs-main implementation snapshot. Guessed Swift 6.2 tag path was unavailable; no fixed-release, loader-security or ABI qualification.

## Source D81

[Replaceable-library plugin pitch](https://forums.swift.org/t/pitch-replaceable-library-plugins/77605)

Inspected: 2025 pitch introduction, motivation and proposed Linux platform/toolchain constraints; deployment without recompiling clients.

Limits: Pitch evidence only; displayed proposal number/link is not accepted/implemented status verification. No active-frame/value migration contract established.

## Source D82

[Swift equality laws and identity](https://raw.githubusercontent.com/swiftlang/swift/main/stdlib/public/core/Equatable.swift)

Inspected: Equatable conformance implementation; substitutability and equivalence laws; === versus == class example.

Limits: Rolling stdlib-main, not fixed Swift 6.2 (tag route unavailable). Signature implementation is not law proof.

## Source D83

[Swift type-checker overload selection](https://raw.githubusercontent.com/swiftlang/swift/main/docs/TypeChecker.md)

Inspected: Approach; constraint generation/function application; Overloading; Polymorphic Types; Constraint Solving and worst-case resource warning.

Limits: Rolling compiler design text; not a release-specific diagnostic/performance qualification or multiple runtime dispatch.

## Source D84

[SwiftCheck property checking](https://raw.githubusercontent.com/typelift/SwiftCheck/master/README.md)

Inspected: forAll/property reflexivity and double-reversal witnesses; shrinking counterexamples; Arbitrary generators.

Limits: Provider master README inspected, not installed or compatibility-qualified for Swift 6.x. 0.12.0 raw route failed; finite tests are not proofs.

## Source D85

[Swift computed properties](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Properties.md)

Inspected: Stored versus computed properties; getters/optional setters; read-only computed var and dot access.

Limits: Rolling book-main, declared Swift 6.4; no purity or fixed-cost guarantee.

## Source D86

[Swift runtime casts](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/TypeCasting.md)

Inspected: is tests; optional as? failed downcast and trapping as! distinction.

Limits: Rolling book-main, declared Swift 6.4; no layout rewrite or identity change inferred.

## Source D87

[Swift type grammar and expression-local inference](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/Types.md)

Inspected: Named versus compound types, tuple compatibility, function types, type aliases, protocol composition, inference limited to an expression/statement.

Limits: Rolling book-main inspected 2026-10-03, declaring Swift 6.4; not a released-toolchain execution or target qualification.

## Source D88

[Swift generic parameter and requirement grammar](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/GenericParametersAndArguments.md)

Inspected: Generic parameters, superclass/conformance/same-type requirements, nested associated-type projection and integer same-value constraints.

Limits: Rolling book-main inspected 2026-10-03, declaring Swift 6.4; not a released-toolchain execution or target qualification.

## Source D89

[Swift SE-0452 integer generic parameters](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0452-integer-generic-parameters.md)

Inspected: Implemented Swift 6.2; Int generic values, literal/parameter arguments, rejected ordinary constants/expressions and metadata deployment limits.

Limits: Implemented version marker and proposal contract; not unrestricted dependent values or arithmetic type normalization.

## Source D90

[Swift compiler author on specialized covariance](https://forums.swift.org/t/how-are-array-and-value-covariant/36064)

Inspected: Slava Pestov's May 2020 explanation: hardcoded Array/Optional/Dictionary conversions, no analogous user-defined variance mechanism.

Limits: Author explanation cross-checked with implemented SE-0309 covariance positions; not a future language roadmap.

## Source D91

[Swift SE-0309 existential covariance boundaries](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0309-unlock-existential-types-for-all-protocols.md)

Inspected: Covariant result/tuple/Optional/Array/Dictionary positions and restrictions on noncovariant Self/associated-type member use.

Limits: Implemented Swift 5.7 proposal; selected covariance rules, not outdated pre-proposal bans.

## Source D92

[Swift optimizer guidance for generic specialization](https://raw.githubusercontent.com/swiftlang/swift/main/docs/OptimizationTips.rst)

Inspected: Generics section: shared generic code, known concrete types and visible definitions permit specialization; WMO visibility.

Limits: Rolling compiler guidance; optimization opportunity, not a guarantee of specialization, speed or code size.

## Source D93

[Swift SE-0216 dynamic-call boundary](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0216-dynamic-callable.md)

Inspected: Implemented Swift 5.0; typed dynamicallyCall desugaring, PythonObject/JSValue binding examples and unsupplied exception-policy details.

Limits: Syntax hook does not introduce a new semantic model or prove an arbitrary foreign binding sound.

## Source D94

[Swift historical generics roadmap](https://raw.githubusercontent.com/swiftlang/swift/main/docs/GenericsManifesto.md)

Inspected: Generic associated types, higher-kinded aspirations and value-parameter/dependent-typing discussion.

Limits: Historical roadmap, not evidence that proposed features shipped; used only to bound unresolved routes.

## Source D95

[Swift compiler-author GADT discussion](https://forums.swift.org/t/generalized-abstract-data-types-gadts/42298/34)

Inspected: Jordan Rose's 2020 discussion of adding GADTs, contrasted with current generic requirement grammar.

Limits: Design discussion is not a current implementation or verified encoding.

## Source D96

[Bow 0.8.0 higher-kinded encoding](https://bow-swift.io/docs/fp-concepts/higher-kinded-types/)

Inspected: Kind<F,A>, witnesses, partial application, Kind2 through Kind10 and force-casting fix whose correspondence the compiler cannot enforce.

Limits: External Bow 0.8.0 documentation; inspected construction, not native HKT or measured safety/performance.

## Source D97

[Bow FunctionK polymorphic object API](https://bow-swift.io/api-docs/Classes/FunctionK.html)

Inspected: FunctionK<F,G> has generic invoke<A>/callAsFunction<A>, accepts and composes FunctionK objects.

Limits: Published external Bow API snapshot; polymorphic-method object, not general rank-N function syntax.

## Source D98

[Swift SE-0390 noncopyable lifetime rules](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0390-noncopyable-structs-and-enums.md)

Inspected: Implemented Swift 5.9 noncopyable values, deinit and discard self rules.

Limits: Selected ownership/destruction rules only; historical restrictions later relaxed are not projected onto current generics. Destruction is not required application-level use.

## Source D99

[SwiftSessions binary protocol API](https://github.com/alessiorubicini/SwiftSessions)

Inspected: Author README: typed Endpoint send/receive continuations, duality, dynamic linearity checks; Swift 5.10+ and 1.0.0 dependency example.

Limits: Rolling repository snapshot with future noncopyable checking explicitly a plan; no execution, liveness or static exactly-once proof.

## Source D100

[Swift compiler architecture and verification scope](https://www.swift.org/documentation/swift-compiler/)

Inspected: Type checking, SIL transformations/verification and generic specialization compiler stages.

Limits: Compiler IR verification does not establish user program proof terms or totality; selected architecture route only.

## Source D101

[Swift compiler module model](https://raw.githubusercontent.com/swiftlang/swift/main/docs/Modules.md)

Inspected: Named module qualification, public interface, independent distribution; module dependency graph cannot cycle although files within one module can.

Limits: Rolling design document contains historical syntax; use stated model with current Access Control and library-evolution documentation, not every example.

## Source D102

[Xcode explicit module dependencies](https://developer.apple.com/documentation/xcode/building-your-project-with-explicit-module-dependencies)

Inspected: Xcode 16 and later dependency scanning and dependency-order module compilation before source compilation.

Limits: Apple build-system scope; default Swift C/Objective-C interoperability, with C++ interoperability and older-language-mode caveats. This does not specify recursive-module initialization.

## Source D103

[Swift SE-0366 consume lifetime operator](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0366-move-function.md)

Inspected: consume ends a binding lifetime; copyable versus noncopyable transfer and use-after-consume checks.

Limits: Implemented Swift 5.9 marker; documentary rules, not execution.

## Source D104

[Swift SE-0377 parameter ownership](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0377-parameter-ownership-modifiers.md)

Inspected: Borrowing, consuming and inout ownership; explicit copy and implicit-copy suppression.

Limits: Implemented Swift 5.9; sharing a reference does not freeze its reachable object.

## Source D105

[Swift SE-0446 nonescapable types](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0446-non-escapable.md)

Inspected: ~Escapable scope restrictions and distinction from future lifetime-dependency machinery.

Limits: Implemented Swift 6.2; not a universal lifetime theorem for unsafe pointers.

## Source D106

[Swift SE-0456 standard-library span properties](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0456-stdlib-span-properties.md)

Inspected: Owner-dependent span properties and conflicting modification examples.

Limits: Implemented Swift 6.2; safe owner-derived views, not arbitrary foreign annotations.

## Source D107

[Swift SE-0493 asynchronous defer](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0493-defer-async.md)

Inspected: Await in async-context defer; reverse order, implicit awaiting before return, inherited isolation.

Limits: Implemented Swift 6.4 marker; supersedes older book await restriction, not deployment validation.

## Source D108

[Swift SE-0504 task cancellation shields](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0504-task-cancellation-shields.md)

Inspected: Sync/async shield, cancellation observations and handlers, child propagation, runtime availability.

Limits: Implemented Swift 6.4; required runtime changes are not back-deployable. Explicit child cancellation and termination remain distinct.

## Source D109

[Swift task cancellation handler API](https://docs.swift.org/latest/documentation/swift/withtaskcancellationhandler%28operation%3Aoncancel%3A%29/)

Inspected: At-most-once handler, already-cancelled operation still runs, concurrent invocation and synchronization risks.

Limits: Rolling official indexed API text; handler notification alone does not await asynchronous release.

## Source D110

[Swift deinitialization guide](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Deinitialization.md)

Inspected: ARC class deinit immediately before deallocation, inherited deinit and resource example.

Limits: Rolling book; its class-only description is supplemented by implemented noncopyable struct/enum proposal SE-0390.

## Source D111

[Swift SE-0322 temporary allocation](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0322-temporary-buffers.md)

Inspected: Scoped typed/raw buffer allocation, automatic storage deallocation, explicit element initialization/destruction.

Limits: Implemented Swift 5.6; no guaranteed stack placement or static prevention of escaped raw pointers.

## Source D112

[Swift Unmanaged reference implementation](https://raw.githubusercontent.com/swiftlang/swift/main/stdlib/public/core/Unmanaged.swift)

Inspected: passRetained/passUnretained, opaque context conversion and manually balanced retain ownership.

Limits: Rolling compiler-main source; fixed-release path was unavailable. Not a stable foreign callback lifetime protocol by itself.

## Source D113

[Swift unsafe pointer implementation](https://raw.githubusercontent.com/swiftlang/swift/main/stdlib/public/core/UnsafePointer.swift)

Inspected: Memory lifecycle, alignment/type binding obligations; temporary withMemoryRebound access and restoration.

Limits: Rolling compiler-main source; explicit unsafe obligations, not safe-reference checking.

## Source D114

[Swift SE-0410 low-level atomics](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0410-atomics.md)

Inspected: Synchronization.Atomic operations, representable types and constrained load/store/update orderings.

Limits: Implemented Swift 6.0; no target-specific throughput or blanket lock-freedom claim.

## Source D115

[Swift SE-0458 strict memory safety](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0458-strict-memory-safety.md)

Inspected: Opt-in diagnostics, unsafe expressions and safe/unsafe declaration annotations.

Limits: Implemented Swift 6.2; warnings can be promoted to errors. Trusted annotations are not isolation or proof.

## Source D116

[Swift safe C++ interoperability](https://www.swift.org/documentation/cxx-interop/safe-interop/)

Inspected: Lifetime/noescape annotations, nonescapable imported views and bounds-safe wrapper generation.

Limits: Swift 6.2 profile; SafeInteropWrappers is experimental and covers limited argument/result shapes. Foreign annotations are trusted.

## Source D117

[Swift declaration attributes and foreign conventions](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/Attributes.md)

Inspected: convention(c) context-free function pointers, block convention and frozen layout evolution restrictions.

Limits: Rolling book; frozen does not promise C field offsets or explicit packing.

## Source D118

[Swift ABI type-layout design](https://raw.githubusercontent.com/swiftlang/swift/main/docs/ABI/TypeLayout.rst)

Inspected: Fragile struct layout, stride/alignment and C-layout differences examined as counterevidence.

Limits: Rolling design document with historical assumptions; not independently current evidence for a user-specified foreign packing contract.

## Source D119

[Embedded Swift official overview](https://docs.swift.org/latest/documentation/embeddedswift/)

Inspected: Freestanding microcontrollers, reduced runtime/reflection and specialization-oriented compilation.

Limits: Official indexed overview calls Embedded Swift experimental; not universal Swift deployment or a board/toolchain qualification.

## Source D120

[Apple Swift MMIO package](https://raw.githubusercontent.com/apple/swift-mmio/main/README.md)

Inspected: Concrete register/macro and unsafeAddress construction; separate package dependency from 0.1.1.

Limits: Rolling first-party external package; attempted volatile implementation routes did not expose a checked access/barrier contract.

## Source D121

[Swift Cell ConstCell and Volatile pitch](https://forums.swift.org/t/pitch-cell-constcell-and-volatile/89582)

Inspected: September 2026 proposed volatile pointer access, aliasing and ordering motivation.

Limits: Awaiting-review pitch, not an implemented standard-library guarantee; retained as counterevidence/unknown route.

## Source D122

[Swift SE-0413 typed throws](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0413-typed-throws.md)

Inspected: Implemented Swift 6.0: thrown-type checking, function types, generic thrown types and rethrows compatibility; revision 6 inference limitation.

Limits: Selected sections, not generalized effect rows, arbitrary contracts or a compiler proof; full closure thrown-type inference was not implemented in 6.0.

## Source D123

[Swift SE-0112 NSError bridging and recovery](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0112-nserror-bridging.md)

Inspected: Swift 3 design: underlying NSError userInfo, RecoverableError option selection and concrete RecoveryAttempter forwarding.

Limits: Foundation/Cocoa bridge and recovery callbacks, not preserved-stack restart semantics; platform availability differs.

## Source D124

[Swift SE-0235 Result](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0235-add-result.md)

Inspected: Implemented Swift 5.0 enum Success/Failure: Error, mapError, flatMap and get contracts.

Limits: Result values do not catch traps or undo external effects.

## Source D125

[Swift System usage and platform scope](https://raw.githubusercontent.com/apple/swift-system/main/README.md)

Inspected: Rolling primary README: explicit FileDescriptor open/closeAfter use and native per-platform interfaces.

Limits: External first-party package; no exact package release or installed-target qualification in this review.

## Source D126

[Swift System descriptor operation implementation](https://raw.githubusercontent.com/apple/swift-system/main/Sources/System/FileOperations.swift)

Inspected: Rolling source: open permissions and raw descriptor construction, read/write forwarding, interruption retry and explicit close.

Limits: Source inspection only; OS descriptor authority is not unforgeable Swift ownership or removal of ambient open access.

## Source D127

[Swift Effect provider examples](https://github.com/Alex-Ozun/swift-effect)

Inspected: Rolling provider README: @Effect console operations, nested handlers and withTestHandler stepwise suspension/resumption.

Limits: External prototype/provider evidence, not core effect checking, multishot continuations, universal interception or verified release compatibility. Raw README and package-file views failed; rendered README was inspected.

## Source D128

[Swift underscored effects attributes](https://raw.githubusercontent.com/swiftlang/swift/main/docs/ReferenceGuides/UnderscoredAttributes.md)

Inspected: Rolling compiler reference: @_effects(readnone/readonly), observable effects, ARC ownership sensitivity and invalid-assumption undefined behavior.

Limits: Underscored unstable optimizer promises are not a demonstrated purity checker.

## Source D129

[CodeQL Swift data-flow and taint models](https://codeql.github.com/docs/codeql-language-guides/analyzing-data-flow-in-swift/)

Inspected: Current primary guide: local/global flow, ConfigSig sources/sinks, password and SQLite taint queries.

Limits: Optional analysis tool and explicit extraction/model/query coverage; not language noninterference or a runtime security barrier.

## Source D130

[Swift Async Algorithms channels](https://github.com/apple/swift-async-algorithms/blob/main/Sources/AsyncAlgorithms/AsyncAlgorithms.docc/Guides/Channel.md)

Inspected: Rolling first-party package guide: send waits for next consumption; finish/fail wake all; cancellation affects the supporting task.

Limits: External package, not AsyncStream buffering generally; no total producer-count/memory bound or measured scheduler latency.

## Source D131

[Swift SE-0329 clocks and instants](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0329-clock-instant-duration.md)

Inspected: Implemented Swift 5.7: Clock.sleep(until:tolerance:), continuous/suspending clocks, cancellation of the wait.

Limits: Selected implemented clock/sleep mechanism; illustrative proposal extensions are not all adopted, and sleeping is not a forced execution timeout.

## Source D132

[Swift SE-0304 structured concurrency](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0304-structured-concurrency.md)

Inspected: Implemented Swift 5.5: child lifetime, task handles/value/result, cancellation and unstructured/detached task distinction.

Limits: No runtime execution, scheduling fairness, hard termination, rollback or bounded resource-use result.

## Source D133

[Swift corelibs Foundation Thread implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/Thread.swift)

Inspected: Current main: start/create thread, cancellation flag, callStackSymbols platform branches.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D134

[Swift 6 data-race safety migration guide](https://raw.githubusercontent.com/swiftlang/swift-migration-guide/main/Guide.docc/DataRaceSafety.md)

Inspected: Swift 6 language mode: isolation domains, region transfer, Sendable and unchecked conformance.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D135

[Swift SE-0433 Mutex](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0433-mutex.md)

Inspected: Implemented Swift 6.0: Synchronization.Mutex scoped access, blocking, recursive locking and fairness limits.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D136

[Swift corelibs Foundation locks and conditions](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/NSLock.swift)

Inspected: Current main: NSLock, NSCondition and NSConditionLock; native thread branches and no-thread no-ops.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D137

[Swift Dispatch concurrent iteration implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-libdispatch/main/src/swift/Queue.swift)

Inspected: Current main: concurrentPerform(iterations:execute:) forwards to dispatch_apply_current.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D138

[Swift SE-0336 distributed actor isolation](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0336-distributed-actor-isolation.md)

Inspected: Implemented Swift 5.7: remote distributed calls, implicit async/throws, actor-system transport boundary.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D139

[Apple Swift Distributed Actors provider](https://github.com/apple/swift-distributed-actors)

Inspected: Provider README: external cluster actor system; beta/source compatibility and deployment scope.

Limits: README provider scope inspected; guessed supervision documentation/source routes failed, so restart-tree details remain unresolved.

## Source D140

[Swift Service Lifecycle 2.x](https://github.com/swift-server/swift-service-lifecycle)

Inspected: README 2.3.0 example: Service.run, ServiceGroup child tasks, signal-triggered ordered shutdown.

Limits: Startup/shutdown witness is not a restart-tree or restart-rate contract.

## Source D141

[Apple Swift Temporal SDK](https://github.com/apple/swift-temporal-sdk)

Inspected: README from 1.0.0: Swift 6.2+, workflow/activity/worker example and external Temporal server; documented platform limits.

Limits: External first-party package, not bundled Swift durability; deployment/storage and supported platform requirements remain.

## Source D142

[Swift Temporal WorkflowDefinition contract](https://github.com/apple/swift-temporal-sdk/blob/main/Sources/Temporal/Worker/Workflow/WorkflowDefinition.swift)

Inspected: Current source protocol comments: deterministic replay, durable workflow definition; Input/Output and handler declarations.

Limits: Selected protocol and shared Temporal history contract; no Swift-specific patch/version API established.

## Source D143

[Temporal workflow determinism contract](https://github.com/temporalio/documentation/blob/main/docs/encyclopedia/workflow/workflow-definition.mdx)

Inspected: Workflow command sequence against recorded history; intrinsic/code-change nondeterminism and SDK boundaries.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D144

[Temporal Workflow ID and Run ID](https://docs.temporal.io/workflow-execution/workflowid-runid)

Inspected: Namespace-scoped single open Workflow ID, reuse/conflict policies and changing Run IDs.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D145

[Apple WWDC25 SwiftData migration examples](https://developer.apple.com/videos/play/wwdc2025/291/)

Inspected: Transcript custom willMigrate/didMigrate, VersionedSchema, ordered SchemaMigrationPlan and iOS 26 lightweight stage.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D146

[Swift SE-0303 build-tool plugins](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0303-swiftpm-extensible-build-tools.md)

Inspected: Implemented Swift 5.6 design: buildCommand inputs/outputs, missing/changed output regeneration versus always-run prebuild; declared security intent.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D147

[Swift SE-0382 expression macros](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0382-expression-macros.md)

Inspected: Swift 5.9: input/output type checking, outside-in AST expansion, makeUniqueName and prohibition on recursive expansion.

Limits: Compile-time plugin computation is not bounded by the recursion rule; proposal sandbox intent alone does not establish host enforcement.

## Source D148

[SwiftGen source templates](https://github.com/SwiftGen/SwiftGen)

Inspected: Stable-branch README: Stencil resource templates produce Swift source in a build phase; separately installed tool.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D149

[SwiftPM host sandbox implementation](https://raw.githubusercontent.com/swiftlang/swift-package-manager/main/Sources/Basics/Sandbox.swift)

Inspected: Current main: macOS sandbox-exec profile; other hosts return original command; default file-read/process allowance, bounded writes/network rules.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D150

[Foundation SF-0006 Expression macro](https://github.com/swiftlang/swift-foundation/blob/main/Proposals/0006-expression-macro.md)

Inspected: Accepted, implementation linked: typed Expression inputs/output and evaluate, constrained StandardPredicateExpression operators.

Limits: Domain-restricted expression staging, not general multi-stage Swift or arbitrary code quotations.

## Source D151

[Swift 6.2 Mirror implementation](https://raw.githubusercontent.com/swiftlang/swift/swift-6.2-RELEASE/stdlib/public/core/Mirror.swift)

Inspected: Release source: reflected children/labels, descendant and CustomReflectable; reflection-enabled build boundary.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D152

[JavaScriptCore JSContext evaluation contract](https://raw.githubusercontent.com/WebKit/WebKit/main/Source/JavaScriptCore/API/JSContext.h)

Inspected: Current WebKit Objective-C header: evaluateScript string/sourceURL, exception handler and exposed global/context objects.

Limits: Apple-host imported API evaluates JavaScript, not arbitrary Swift; host-exposed callbacks are an authority boundary, not OS containment.

## Source D153

[Swift SE-0166 archival serialization](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0166-swift-archival-serialization.md)

Inspected: Swift 4: Codable synthesis eligibility, CodingKeys, custom encoder/decoder and manual overrides.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D154

[Swift developer discussion of editor placeholders](https://forums.swift.org/t/curtailing-the-power-of-editorplaceholderexpr/26969)

Inspected: 2019 compiler-developer discussion distinguishes historical playground behavior from proposed source diagnostics.

Limits: Historical discussion only; current release header raw/GitHub routes failed. No current typed-hole execution/context contract established.

## Source D155

[Foundation FileManager implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/FileManager.swift)

Inspected: Rolling corelibs main 2026-10-04: create/copy/move/remove, enumeration, itemReplacementDirectory permissions and collision loop; Windows replacement gap.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D156

[Foundation FileHandle implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/FileHandle.swift)

Inspected: read up to count, partial-write/EINTR loop, synchronize/close throwing, deinit cleanup.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D157

[Foundation InputStream and OutputStream implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/Stream.swift)

Inspected: Buffer availability, read/write counts, open/close/errors; no general explicit buffered-writer flush contract established.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D158

[Foundation Process implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/Process.swift)

Inspected: Launch errors and Pipe/FileHandle standard streams; parent/child pipe-end management and terminate.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D159

[Foundation JSONSerialization implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/Foundation/JSONSerialization.swift)

Inspected: Malformed input, finite-number validity and NSNumber Int/Decimal/Double conversion.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D160

[Foundation Data file-writing implementation](https://raw.githubusercontent.com/swiftlang/swift-foundation/main/Sources/FoundationEssentials/Data/Data+Writing.swift)

Inspected: Atomic-option temporary file, including destination-parent and FOUNDATION_FRAMEWORK sandbox replacement-directory branches; exclusive creation, rename and non-atomic DOS fallback; not crash-durability certification.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D161

[Foundation URL path implementation](https://raw.githubusercontent.com/swiftlang/swift-foundation/main/Sources/FoundationEssentials/URL/URL.swift)

Inspected: Path construction, standardized and resolvingSymlinksInPath distinct operations.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D162

[Foundation URLComponents implementation](https://raw.githubusercontent.com/swiftlang/swift-foundation/main/Sources/FoundationEssentials/URL/URLComponents.swift)

Inspected: Decoded versus percent-encoded query items, invalid percent-encoded setter fatal error.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D163

[Apple FileManager URL enumeration](https://developer.apple.com/documentation/foundation/filemanager/enumerator%28at%3Aincludingpropertiesforkeys%3Aoptions%3Aerrorhandler%3A%29?language=_5)

Inspected: Current indexed API: error handler continue/stop, no symlink recursion, encountered mount-point behavior.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D164

[Apple FSEvents reconciliation flag](https://developer.apple.com/documentation/coreservices/1455361-fseventstreameventflags/kfseventstreameventflagmustscansubdirs)

Inspected: macOS MustScanSubDirs, event coalescing and dropped-event rescan scope.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D165

[FoundationNetworking URLSession implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/FoundationNetworking/URLSession/URLSession.swift)

Inspected: Client task/delegate model, data/upload/download and invalidation; libcurl implementation distinct from Darwin.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D166

[FoundationNetworking URLSession configuration](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/FoundationNetworking/URLSession/URLSessionConfiguration.swift)

Inspected: Request/resource timeouts, cookie stores, ephemeral behavior, ignored per-host cap and unavailable non-Darwin options.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D167

[FoundationNetworking HTTP protocol implementation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/FoundationNetworking/URLSession/HTTP/HTTPURLProtocol.swift)

Inspected: Redirect delegation/20-hop cap and method construction; timeout reset TODO limits stated configuration contract.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D168

[FoundationNetworking cookie storage](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/FoundationNetworking/HTTPCookieStorage.swift)

Inspected: Host matching, acceptance policies; non-session unexpired cookies persisted, ephemeral storage excluded.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D169

[SwiftNIO 2 components and support policy](https://raw.githubusercontent.com/apple/swift-nio/main/README.md)

Inspected: External Apple package; NIOPosix/NIOHTTP1/NIOWebSocket components, target/toolchain table; NIOTLS is not TLS implementation.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D170

[SwiftNIO socket bootstraps](https://raw.githubusercontent.com/apple/swift-nio/main/Sources/NIOPosix/Bootstrap.swift)

Inspected: Client/Server/Datagram bootstrap; 10-second connect default, addressed datagrams, compatible event loops and closeFuture.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D171

[SwiftNIO blocking host resolution](https://raw.githubusercontent.com/apple/swift-nio/main/Sources/NIOCore/SocketAddresses.swift)

Inspected: makeAddressResolvingHost uses blocking getaddrinfo, first result, error and unsupported-target boundaries.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D172

[SwiftNIO SSL client policy](https://raw.githubusercontent.com/apple/swift-nio-ssl/main/Sources/NIOSSL/TLSConfiguration.swift)

Inspected: External BoringSSL-backed NIOSSL: full verification/default trust roots; inspected default minimum tlsv1 and maximum nil, not a hardened-policy endorsement.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D173

[AsyncHTTPClient streaming and lifecycle](https://raw.githubusercontent.com/swift-server/async-http-client/main/README.md)

Inspected: Swift Server community external package: async response body backpressure, collect(upTo:), timeout and owned-client shutdown.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D174

[AsyncHTTPClient client configuration](https://raw.githubusercontent.com/swift-server/async-http-client/main/Sources/AsyncHTTPClient/HTTPClient.swift)

Inspected: ConnectionPool configuration and idle timeout; explicit client/group lifecycle.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D175

[Vapor 4 server configuration](https://docs.vapor.codes/advanced/server/)

Inspected: Vapor 4 docs, separate from 5 alpha: bind address, server transport, TLS and HTTP versions.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D176

[Vapor 4 routing and body limits](https://docs.vapor.codes/basics/routing/)

Inspected: Routing, default 16KB collection/413 error, per-route collect or stream/drain.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D177

[SwiftNIO WebSocket frame decoder](https://raw.githubusercontent.com/apple/swift-nio/main/Sources/NIOWebSocket/WebSocketFrameDecoder.swift)

Inspected: Frame bounds/control-frame validation and masking; low-level codec, not a complete bounded message/session policy.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D178

[Swift ArgumentParser manual parsing](https://apple.github.io/swift-argument-parser/documentation/argumentparser/manualparsing/)

Inspected: External Apple package: ParsableArguments/Command, parse variants, validate and help/errors.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D179

[SQLKit driver-neutral SQL API](https://raw.githubusercontent.com/vapor/sql-kit/main/README.md)

Inspected: External Vapor SQLDatabase, query builders/binds and separate dialect/driver packages.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D180

[GRDB SQLite toolkit](https://raw.githubusercontent.com/groue/GRDB.swift/master/README.md)

Inspected: GRDB 7.11.1 current maintainer README: SQLite deployment, Queue/Pool/WAL, write and inTransaction, interruption/SQLITE_ABORT limits.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D181

[GRDB maintainer README rendered on Swift Package Index](https://swiftpackageindex.com/groue/GRDB.swift)

Inspected: Indexed full maintainer README and 7.11.1 requirements; transaction interruption and callback-versus-commit distinction. DocC transaction URL was unavailable.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D182

[CodableCSV format and failure contracts](https://raw.githubusercontent.com/dehesa/CodableCSV/master/README.md)

Inspected: Install example 0.6.7: delimiters/escaping/header/encoding, throwing readRow versus crashing Sequence, streaming/presampling.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D183

[TOMLKit parser and encoder](https://raw.githubusercontent.com/LebJe/TOMLKit/main/README.md)

Inspected: Install example 0.5.0, toml++ wrapper, TOMLTable typed conversion and parse positions; precise bundled TOML revision not established.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D184

[TOMLKit build and platform manifest](https://raw.githubusercontent.com/LebJe/TOMLKit/main/Package.swift)

Inspected: Apple deployment minima and local CTOML dependency; no externally pinned toml++ version resolved by manifest.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D185

[Swift Configuration typed external providers](https://github.com/apple/swift-configuration)

Inspected: External Apple package current README: environment/file providers and typed ConfigReader; application invariants remain separate.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D186

[SwiftLog API and backend boundary](https://raw.githubusercontent.com/apple/swift-log/main/README.md)

Inspected: External Apple Logging package: levels, metadata and separately selected backend.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D187

[Swift Metrics API and cardinality guidance](https://raw.githubusercontent.com/apple/swift-metrics/main/README.md)

Inspected: External Apple metrics API/2.x: counter/recorder/timer/gauge and backend; avoid dynamically unbounded label/dimension combinations.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D188

[Swift Crypto implementation scope](https://raw.githubusercontent.com/apple/swift-crypto/main/README.md)

Inspected: Apple CryptoKit re-export where available, otherwise bundled BoringSSL/XKCP; CryptoExtras boundary, not compliance qualification.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D189

[ZIPFoundation archive streaming](https://raw.githubusercontent.com/weichsel/ZIPFoundation/development/README.md)

Inspected: External ZIP library current development docs: create/update/extract and bounded chunk size/progress.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D190

[ZIPFoundation extraction containment](https://raw.githubusercontent.com/weichsel/ZIPFoundation/development/Sources/ZIPFoundation/FileManager+ZIP.swift)

Inspected: Current entry containment and symlinksValidWithin default destination; CRC checks and cancellation, not aggregate expansion limit.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D191

[FoundationXML parsing and entity policies](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/Sources/FoundationXML/XMLParser.swift)

Inspected: SAX delegate/stream parser; external entities default disabled, never/noNetwork/sameOrigin/always policy; errors/abort.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D192

[Foundation TimeZone data and versions](https://developer.apple.com/documentation/foundation/timezone?changes=_6)

Inspected: Named zones/current versus autoupdatingCurrent, timeZoneDataVersion; host data, not a frozen database.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D193

[Swift system random generator](https://developer.apple.com/documentation/swift/systemrandomnumbergenerator?changes=latest_major%2Clatest_major%2Clatest_major%2Clatest_major&language=objc_5%2Cobjc_5%2Cobjc_5%2Cobjc_5)

Inspected: Automatic seed/thread safety and Apple/Linux/Windows providers; cryptographic quality can vary by platform.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D194

[GameplayKit repeatable Mersenne Twister seed](https://developer.apple.com/documentation/gameplaykit/gkmersennetwisterrandomsource/seed)

Inspected: Apple framework: equal seed reproduces sequence; distinct from secure-byte source.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D195

[GameplayKit non-cryptographic random services](https://developer.apple.com/documentation/gameplaykit/gkrandomsource)

Inspected: Independent deterministic game random sources; explicitly not cryptographically robust.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D196

[Apple Security secure random bytes](https://developer.apple.com/documentation/security/secrandomcopybytes%28_%3A_%3A_%3A%29?preferredLanguage=occ)

Inspected: SecRandomCopyBytes kSecRandomDefault, caller buffer/count, check errSecSuccess before use.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D197

[Apple Compression stream processing](https://developer.apple.com/documentation/compression/compression_stream_process%28_%3A_%3A%29)

Inspected: Caller source/destination buffers, OK/END/ERROR, finalization and truncation caveat, destroy API.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D198

[SwiftNIO channel I/O and close](https://raw.githubusercontent.com/apple/swift-nio/main/Sources/NIOCore/Channel.swift)

Inspected: write versus writeAndFlush, isWritable, close promise versus closeFuture.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D199

[Swift Crypto SHA-2 API](https://raw.githubusercontent.com/apple/swift-crypto/main/Sources/Crypto/Digests/HashFunctions_SHA2.swift)

Inspected: SHA256/SHA384/SHA512 incremental update/finalize versus one-shot hashing.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D200

[Foundation Calendar missing-time policy](https://developer.apple.com/documentation/foundation/calendar/matchingpolicy/nexttimepreservingsmallercomponents)

Inspected: Missing time next/previous/strict alternatives and lower-component retention.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D201

[Foundation Calendar repeated-time policy](https://developer.apple.com/documentation/foundation/calendar/repeatedtimepolicy)

Inspected: Explicit first/last occurrence for civil-time overlap.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D202

[Apple Compression format choices](https://developer.apple.com/documentation/compression/compression_zlib?changes=_2_8_1_1&language=objc)

Inspected: COMPRESSION_ZLIB encodes raw RFC1951 DEFLATE at level 5; distinguish named algorithm from gzip/zlib wrapper format.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D203

[SwiftNIO file BufferedReader implementation](https://github.com/apple/swift-nio/blob/main/Sources/_NIOFileSystem/BufferedReader.swift)

Inspected: BufferedReader readFromFile/read(count): at-most reads, short-read EOF, absolute offset advancement; default512KiB capacity and typed byte buffer.

Limits: Selected primary sections inspected 2026-10-04. External SwiftNIO 2 _NIOFileSystem rolling main snapshot, not installed-version or runtime qualification.

## Source D204

[SwiftNIO file BufferedWriter implementation](https://github.com/apple/swift-nio/blob/main/Sources/_NIOFileSystem/BufferedWriter.swift)

Inspected: write/flush/withBufferedWriter: capacity-triggered writes, explicit throwing flush, ignored delegated write count, buffer update only after successful await, teardown flush; not an independent arbitrary-short-write loop.

Limits: Selected primary sections inspected 2026-10-04. External SwiftNIO 2 _NIOFileSystem rolling main snapshot, not installed-version or runtime qualification.

## Source D205

[SwiftNIO scoped file access](https://github.com/apple/swift-nio/blob/main/Sources/_NIOFileSystem/FileSystemProtocol.swift)

Inspected: withFileHandle reading/writing wrappers: handle must not escape; withUncancellableTearDown schedules close after closure, write failure closes with makeChangesVisible:false. No teardown error-precedence or host-abort guarantee inferred.

Limits: Selected primary sections inspected 2026-10-04. External SwiftNIO 2 _NIOFileSystem rolling main snapshot, not installed-version or runtime qualification.

## Source D206

[SwiftNIO writable file-handle contract](https://github.com/apple/swift-nio/blob/main/Sources/_NIOFileSystem/FileHandleProtocol.swift)

Inspected: WritableFileHandleProtocol write returns byte count and rejects nonzero offsets on unseekable files; close throws, avoids resource leaks, invalidates later calls, and makeChangesVisible matters only with transactionalCreation.

Limits: Selected primary sections inspected 2026-10-04. External SwiftNIO 2 _NIOFileSystem rolling main snapshot, not installed-version or runtime qualification.

## Source D207

[SwiftPM main - Adding dependencies and version resolution](https://docs.swift.org/swiftpm/documentation/packagemanagerdocs/addingdependencies/)

Inspected: 2026-10-04 rolling documentation: package requirements, implicit resolution, binaryTarget checksum; not a local installation test.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D208

[SwiftPM main - ResolvingPackageVersions](https://github.com/swiftlang/swift-package-manager/blob/main/Sources/PackageManagerDocs/Documentation.docc/ResolvingPackageVersions.md)

Inspected: 2026-10-04: top-level Package.resolved, ignored dependency lockfiles, force-resolved-versions failure.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D209

[SwiftPM main - SwiftBuild options](https://github.com/swiftlang/swift-package-manager/blob/main/Sources/PackageManagerDocs/Documentation.docc/SwiftBuild.md)

Inspected: 2026-10-04: resolution, skip-update, sandbox and cross-target/static-runtime options; flags alone do not establish network confinement.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D210

[SwiftPM main - Package registry usage](https://github.com/swiftlang/swift-package-manager/blob/main/Documentation/PackageRegistry/PackageRegistryUsage.md)

Inspected: 2026-10-04: checksum fingerprints, strict/warn, signed archives/manifests, publisher TOFU and configurable trust roots.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D211

[SwiftPM main - Plugins](https://github.com/swiftlang/swift-package-manager/blob/main/Sources/PackageManagerDocs/Documentation.docc/Plugins.md)

Inspected: 2026-10-04: separate plugin process, platform-dependent sandbox, temporary writes and permission-requested package writes.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D212

[Apple - Swift packages with Xcode Cloud](https://developer.apple.com/documentation/xcode/building-swift-packages-or-swift-playground-app-projects-with-xcode-cloud?changes=latest_minor)

Inspected: 2026-10-04: app project/workspace hosting a local package and checked-in Package.resolved.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D213

[Anchore - Swift coverage](https://oss.anchore.com/docs/capabilities/swift/)

Inspected: 2026-10-04, page modified 2026-05-22: Syft SwiftPM lockfile cataloger and Grype NVD/CPE matching configuration; not all advisories.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D214

[Swift compiler maintainer - path remapping and hermetic builds](https://forums.swift.org/t/standardizing-support-for-path-remappings-hermetic-builds-and-indexing/56713)

Inspected: 2022 maintainer account inspected 2026-10-04: existing debug/coverage/cwd flags versus proposed index remapping; historical, not a complete current reproducibility recipe.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D215

[Swift - REPL and debugger](https://www.swift.org/documentation/lldb/)

Inspected: 2026-10-04: integrated REPL/debugging, breakpoints, expression evaluation; matched compiler and LLDB required.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D216

[SourceKit-LSP main README](https://raw.githubusercontent.com/swiftlang/sourcekit-lsp/main/README.md)

Inspected: 2026-10-04: completion/navigation, toolchain distribution, SwiftPM/compile_commands projects and stale global-index caveat.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D217

[swift-format main README](https://raw.githubusercontent.com/swiftlang/swift-format/main/README.md)

Inspected: 2026-10-04: Swift 6 distribution, syntax-version compatibility, configurable format/lint, strict failure and ignore-unparsable behavior.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D218

[OSS-Fuzz - integrating Swift](https://google.github.io/oss-fuzz/getting-started/new-project-guide/swift-lang/)

Inspected: 2026-10-04: concrete byte-input harness, Swift builder, libFuzzer engine and address/thread sanitizers.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D219

[SwiftCheck - properties and shrinking](https://github.com/typelift/SwiftCheck)

Inspected: 2026-10-04 author README sections forAll, generators, rejected preconditions and shrinking; dependency example 0.8.1, current compatibility not executed.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D220

[Apple - testing and performance](https://developer.apple.com/documentation/technologyoverviews/testing-and-performance)

Inspected: 2026-10-04: Xcode tests and Instruments resource, time, memory and blocking metrics.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D221

[Swift Testing main README](https://raw.githubusercontent.com/swiftlang/swift-testing/main/README.md)

Inspected: 2026-10-04: @Test/#expect, parameterized parallel execution, bundled since Swift 6, platform qualification distinguishes build-only.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D222

[Swift driver main - generated options](https://raw.githubusercontent.com/swiftlang/swift-driver/main/Sources/SwiftOptions/Options.swift)

Inspected: debug/coverage/file prefix maps, prefix-map-sourceinfo, serialized diagnostic and incremental options; narrow controls, not whole-build determinism.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D223

[Swift driver documentation - incremental builds](https://github.com/swiftlang/swift/blob/main/docs/Driver.md)

Inspected: Incremental Builds: swift-dependencies, cross-file invalidation, opaque version-sensitive swiftdeps. Historical-looking surrounding driver prose not a current whole-module performance claim.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D224

[SwiftDiagnostics main - Diagnostic.swift](https://raw.githubusercontent.com/swiftlang/swift-syntax/main/Sources/SwiftDiagnostics/Diagnostic.swift)

Inspected: Diagnostic structure: node, position, diagnosticID, source converter, highlights, notes and fixIts; no cross-version identifier stability assertion.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D225

[Swift 6.4 - Static Linux SDK guide](https://www.swift.org/documentation/articles/static-linux-getting-started.html)

Inspected: Matching SDK/toolchain; fully static Linux executable including libc, Linux syscall dependency and static third-party linkage requirement.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D226

[SE-0495 - C-compatible functions and enums](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0495-cdecl.md)

Inspected: Implemented Swift 6.3: @c global functions/C-representable signatures, integer enums, generated header, ABI changes and future struct support.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D227

[Swift 6.4 - WebAssembly SDK guide](https://www.swift.org/documentation/articles/wasm-getting-started.html)

Inspected: Wasm SDK, browser/WASI and matching toolchain; full versus experimental Embedded Swift SDKs, WasmKit CLI.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D228

[WasmKit main README](https://raw.githubusercontent.com/swiftwasm/WasmKit/main/README.md)

Inspected: Bundled CLI since Swift 6.2 Linux/macOS; external embeddable library, WASI/import support and feature table; no Wasm GC support.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D229

[WasmKit - register-based interpreter design](https://raw.githubusercontent.com/swiftwasm/WasmKit/main/Documentation/RegisterMachine.md)

Inspected: Instruction translation and direct/token-threaded interpreter; Swift stdlib Wasm tests discussed, not native code generation or a new measured speed claim.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D230

[Swift main - immediate execution implementation](https://raw.githubusercontent.com/swiftlang/swift/main/lib/Immediate/Immediate.cpp)

Inspected: RunImmediately creates SwiftJIT, materializes/runs main, handles load/compile failures and retains JIT to avoid unsafe runtime unmapping; lazy AST route asserts macOS.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D231

[MLX Swift main - Metal kernel implementation](https://raw.githubusercontent.com/ml-explore/mlx-swift/main/Source/MLX/MLXFastKernel.swift)

Inspected: Apple-platform conditional MLXFast.metalKernel, Metal source body, grid/shape/template inputs, C bridge calls, deinit, and non-Metal fatal-error stub.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D232

[SourceKit-LSP main - rename implementation](https://raw.githubusercontent.com/swiftlang/sourcekit-lsp/main/Sources/SourceKitLSP/Rename.swift)

Inspected: rename/prepareRename: USR and cross-language names, snapshot/index use, deleted-file checking, old-name mismatch skipping, local fallback and WorkspaceEdit.changes without a global expected-version transaction.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D233

[SourceKit-LSP - refactoring actions](https://github.com/swiftlang/sourcekit-lsp/blob/main/Documentation/Refactoring%20Actions.md)

Inspected: Code Actions, concrete async/conformance refactorings, sourcekitd semantic versus SwiftSyntax syntactic actions, diagnostic quickfixes.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D234

[Apple Xcode - external agent MCP access](https://developer.apple.com/documentation/xcode/giving-external-agents-access-to-xcode)

Inspected: Current indexed official article: user enablement, mcpbridge, multiple clients and project access. Direct HTML extraction lacked body; indexed article inspected, not tool schemas.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D235

[Apple Xcode - extending and customizing agents](https://developer.apple.com/documentation/xcode/extending-and-customizing-agents/)

Inspected: Permission controls for commands/tools, allow/deny and agent configuration; user-controlled settings, not non-bypassable language authority.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D236

[Apple Xcode - running tests and interpreting results](https://developer.apple.com/documentation/xcode/running-tests-and-interpreting-results?changes=_3)

Inspected: Current indexed primary sections: xcodebuild test results bundle, coverage/logs and repeatable tests; no automatic proposal/source-digest attestation.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D237

[SwiftEval 2025 v1](https://arxiv.org/html/2505.24324v1)

Inspected: Sections III/IV/VI: 28 handcrafted tasks, 44 models, pass@1, 20 samples and Swift5.10/macOS14.6.1; no measured agent-task cost conjunction established.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D238

[SourceKit-LSP main - configuration](https://github.com/swiftlang/sourcekit-lsp/blob/main/Documentation/Configuration%20File.md)

Inspected: cancelTextDocumentRequestsOnEditAndClose, background indexing options, restart on config change and unstable configuration schema.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D239

[Swift SE-0527 RigidArray and UniqueArray](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0527-rigidarray-uniquearray.md)

Inspected: Read 2026-10-12: raw main header Implemented (Swift 6.4) (the GitHub HTML render still showed Accepted); RigidArray/UniqueArray with Element: ~Copyable; UniqueArray geometric growth with an unspecified factor; RigidArray fixed capacity, append when full traps; no copy-on-write, explicit clone() only for Copyable elements; span/mutableSpan access.

Limits: Proposal text, not an executed toolchain; growth factor and allocation-failure behavior are not specified.

## Source D240

[Swift SE-0447 Span](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0447-span-access-shared-contiguous-storage.md)

Inspected: Read 2026-10-12: Implemented (Swift 6.2); Span is Copyable and ~Escapable, Element may be noncopyable; bounds-checked subscript plus subscript(unchecked:); not a Collection; initial spans scoped to closures pending lifetime annotations.

Limits: Proposal text; later owner-derived span properties are in D106. No execution.

## Source D241

[Swift SE-0488 extracting() slicing](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0488-extracting.md)

Inspected: Read 2026-10-12: Implemented (Swift 6.2); extracting(_:) on Span/MutableSpan/RawSpan and unsafe buffers returns a same-type slice over a range and traps on invalid positions; extracting(unchecked:) is @unsafe.

Limits: Proposal text; memory sharing is implied by lifetime annotations rather than stated as a separate guarantee. No execution.

## Source D242

[Swift SE-0499 ~Copyable/~Escapable in simple standard library protocols](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0499-support-non-copyable-simple-protocols.md)

Inspected: Read 2026-10-12: Implemented (Swift 6.4); Equatable and Comparable gain borrowing requirements and admit ~Copyable & ~Escapable conformers, Hashable likewise; CustomStringConvertible/TextOutputStream families; Optional/Result Equatable/Hashable for such payloads.

Limits: Does not describe compiler-synthesized conformances for noncopyable types; no execution.

## Source D243

[Swift 6.4 release announcement](https://www.swift.org/blog/swift-6.4-released/)

Inspected: Read 2026-10-12: Swift 6.4 released 2026-09-15; lists SE-0507 borrow/mutate accessors, noncopyable Equatable/Comparable/Hashable, SE-0519 Ref/MutableRef, SE-0532 noncopyable Optional access, SE-0517 UniqueBox, SE-0527 UniqueArray, SE-0516 borrowing iteration, SE-0493 async defer, SE-0504 cancellation shields and Embedded Swift existential/untyped-throws support.

Limits: Release summary; normative details are in the individual proposals. No execution.
