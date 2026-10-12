# Rust detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/rust.md) · [Detail owner](../details/rust.json)

Reviewed: 2026-10-12 UTC. Scope: Rolling stable Rust Reference and std 1.99.0 (b940084d7 2026-09-28); 2026-10-12 recheck confirmed 1.99.0 (released 2026-10-01) is still current stable and std pages still show that build. Edition 2024 differences, named external providers and nightly exceptions stated separately. No new execution.

F01-F04: all 68 frozen questions source-reviewed in checkpoint 002; 66 classified, 2 investigated unknowns. Source scope is not whole-language completion. Other families retain inherited evidence, not revalidation; receipt: experiments/process-018/rust-basics-review-002.json. Checkpoint 004 freshly reviews all 30 F05-F06 questions (including 8 inherited cells): 30 classified, 0 unknown; separate-agent acceptance pending. Receipt: experiments/process-018/rust-go-text-numeric-review-004.json. Other families are not revalidated by checkpoint 004. 2026-10-12 check: reviewed all 76 F03/F04/F07/F12/F15/F23/F24 claims plus absent/not_applicable and version statements. Re-read today: S1, S2, S3, D20, D75, D96, the alloc sort/sort_by_key/sort_by_cached_key docs and get_unchecked text behind D7, D32, D62, D142 (now 0.6.1), D144 and the 1.88-1.99 release posts (1.90 not read). Other cited pages were not re-fetched (WebFetch rate limits); the std/Reference build is unchanged (1.99.0, b940084d7) since the 2026-10-03 review. Corrected or extended 7 claims (F03.pattern_guards if-let guards since 1.95; F09.variadic_arguments C-variadic definitions since 1.99; F07.higher_order AsyncFn* traits; F15.value_parameters inferred const; F24.effect_types and F24.effect_polymorphism corophage 0.6.1; F28.conditional_compilation cfg_select!) using D184-D186 and S2. The never type, const-parameter arithmetic in types and specialization remain unstable. Priority unknowns F03.view_patterns and F23.conditions_restarts left unknown. No execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | Local let bindings prohibit reassignment unless mut; this is not deep immutability of referenced state. | [D2](#source-d2), [D8](#source-d8), [D11](#source-d11) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | Local let bindings prohibit reassignment unless mut; this is not deep immutability of referenced state. | [D2](#source-d2), [D8](#source-d8), [D11](#source-d11) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Bindings follow source scopes and may shadow earlier locals. Const/static items, const parameters and struct/enum constructors cannot be shadowed by pattern bindings; local scope does not extend into nested items. | [D2](#source-d2), [D9](#source-d9) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | Reference scopes establish lexical locals; LocalKey supplies explicitly named thread-local storage, not caller-environment name resolution. No dynamic-binding construction was qualified in this packet. | [D9](#source-d9), [D33](#source-d33) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Bindings follow source scopes and may shadow earlier locals. Const/static items, const parameters and struct/enum constructors cannot be shadowed by pattern bindings; local scope does not extend into nested items. | [D2](#source-d2), [D9](#source-d9) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | language | A local may be declared without an initializer, but reads require initialization along every reachable control-flow path. | [D2](#source-d2), [D8](#source-d8) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | A typed const item is evaluated as a constant and inlined at use sites; unlike let, it need not designate one storage location. | [D10](#source-d10) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if/else and if let are expressions with compatible branch results; chained let conditions require edition 2024. A missing else produces unit. | [D5](#source-d5) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | Boolean && skips its right operand when false; \|\| skips it when true. | [D11](#source-d11) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Named fn calls pass parameters and return values; explicit return exits before the body tail expression. | [D4](#source-d4) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | Named fn calls pass parameters and return values; explicit return exits before the body tail expression. | [D4](#source-d4) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | The documented list methods recursively call themselves. This qualifies ordinary self-recursion, not bounded stack consumption or a termination proof. | [D6](#source-d6) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | Assignment is an expression usable within another expression, but its result is unit (), not the assigned value. | [D11](#source-d11) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | Listed operands, including call arguments, run left-to-right. Simple assignment evaluates RHS before the target; compound assignment differs for primitive operands versus trait dispatch. Short-circuit operands are conditional. | [D11](#source-d11), [D12](#source-d12) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while tests before entry; for consumes IntoIterator; loop repeats unconditionally. Nested loops allow labeled break/continue. Labels target enclosing loops, not arbitrary program positions. | [S10](../profiles/rust.md#source-s10) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | constructible | Rust by Example performs body work then conditionally breaks from loop. This supplies postcondition behavior without do-while syntax, not a syntax-preserving translation: continue before the test skips it, so continue/break paths need explicit preservation. | [D13](#source-d13), [S10](../profiles/rust.md#source-s10) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | for can consume integer ranges: a..b excludes b, a..=b includes b; ranges are not C-style three-clause for syntax. | [S10](../profiles/rust.md#source-s10), [D35](#source-d35) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | while tests before entry; for consumes IntoIterator; loop repeats unconditionally. Nested loops allow labeled break/continue. Labels target enclosing loops, not arbitrary program positions. | [S10](../profiles/rust.md#source-s10) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | while tests before entry; for consumes IntoIterator; loop repeats unconditionally. Nested loops allow labeled break/continue. Labels target enclosing loops, not arbitrary program positions. | [S10](../profiles/rust.md#source-s10) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | while tests before entry; for consumes IntoIterator; loop repeats unconditionally. Nested loops allow labeled break/continue. Labels target enclosing loops, not arbitrary program positions. | [S10](../profiles/rust.md#source-s10) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | while tests before entry; for consumes IntoIterator; loop repeats unconditionally. Nested loops allow labeled break/continue. Labels target enclosing loops, not arbitrary program positions. | [S10](../profiles/rust.md#source-s10) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | while tests before entry; for consumes IntoIterator; loop repeats unconditionally. Nested loops allow labeled break/continue. Labels target enclosing loops, not arbitrary program positions. | [S10](../profiles/rust.md#source-s10) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | language | break EXPR yields a value from loop or a labeled block. Ordinary while/for expressions return unit. | [S10](../profiles/rust.md#source-s10) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | partial | Nightly explicit_tail_calls supplies experimental become tail transfers. The tracking issue records target/ABI and by-value constraints and unaccepted RFC status; ordinary stable recursive calls have no qualified bounded-stack guarantee here. | [D14](#source-d14), [D15](#source-d15) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | while tests before entry; for consumes IntoIterator; loop repeats unconditionally. Nested loops allow labeled break/continue. Labels target enclosing loops, not arbitrary program positions. | [S10](../profiles/rust.md#source-s10) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | The complete stable loop grammar has loop/while/for/labeled-block forms but no exhaustion-else clause. Explicit state or value exits are alternatives, not completion syntax. | [S10](../profiles/rust.md#source-s10) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | tooling | The separate Verus verifier's rolling guide checks annotated Rust-subset while invariants and decreases obligations. Loop isolation requires explicit facts; this is not built-in stable rustc checking. No Verus release/toolchain or proof run qualified. | [D16](#source-d16) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | Stable expression/statement grammar supplies structured break, continue and return, not arbitrary label jumps. Loop labels only identify enclosing breakable constructs; this claim excludes macro DSLs and FFI. | [D12](#source-d12), [D2](#source-d2), [S10](../profiles/rust.md#source-s10) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Nominal structs provide named typed fields; default physical field layout is unspecified unless an appropriate repr is selected. | [D17](#source-d17) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Tuple types are heterogeneous positional products with numbered fields; unit is the zero-field tuple. | [D19](#source-d19) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Enums declare unit alternatives or alternatives carrying tuple/named-field payloads. Discriminants do not alone promise a foreign representation. | [D18](#source-d18) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Enums declare unit alternatives or alternatives carrying tuple/named-field payloads. Discriminants do not alone promise a foreign representation. | [D18](#source-d18) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Struct/tuple/enum patterns bind components. Plain let requires an irrefutable pattern unless paired with diverging else; borrowing/moves follow binding modes, with edition-2024 restrictions. | [S15](../profiles/rust.md#source-s15), [D2](#source-d2) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | match selects arms by structural patterns against a scrutinee; value/place matching affects moving versus borrowing. | [S15](../profiles/rust.md#source-s15), [D20](#source-d20) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | rustc rejects non-exhaustive match coverage and refutable plain bindings through usefulness checking. Empty-type/unsafe-place subtleties and experimental pattern extensions are not a proof of all semantic reachability. | [D21](#source-d21) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | An arm's if guard refines a successful pattern; failure proceeds to later matches. With or-patterns a side-effecting guard can run more than once; successful movement follows the guard. 2026-10-12 recheck: since Rust 1.95.0 a guard may also be an if-let pattern or an &&-chain of let/boolean operands whose bindings reach the arm body (\|\| is then disallowed); like boolean guards, these do not count toward exhaustiveness. Guards hold a shared borrow of the scrutinee, so they cannot mutate it. | [D20](#source-d20), [D185](#source-d185) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | The documented recursive enum stores its next List behind Box, avoiding an infinitely sized inline value. | [D6](#source-d6) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Struct { field: value, ..base } moves or copies omitted fields from the same struct type. All fields must be visible; non-Copy fields need not leave base fully usable. | [D22](#source-d22) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | p \| q alternatives must introduce the same bindings with matching types/modes; implicit coercion does not reconcile incompatible alternatives. | [S15](../profiles/rust.md#source-s15) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | Patterns and match rules qualify ordinary destructuring, computed scrutinees and guards, but not a reusable representation-hiding active/view-pattern mechanism. No named macro/provider construction was established. | [S15](../profiles/rust.md#source-s15), [D20](#source-d20) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | [T; N] has compile-time fixed usize extent; allocation location is independent of extent. | [D24](#source-d24) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | Vec owns contiguous elements; push is amortized O(1), with reallocation at exhausted capacity. No particular growth factor is guaranteed; reallocation invalidates raw element pointers. | [D3](#source-d3), [D26](#source-d26) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | language | &[T] and &mut [T] borrow sequence views without copying. [T] is unsized; Box<[T]> owns storage, so slice type alone does not imply borrowing. | [D25](#source-d25) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | language | Reference examples construct nested fixed arrays and index as a[i][j]; shape is encoded by nested extents, not runtime rank. External ndarray 0.17.2 separately supplies dynamic dimensions, shape/strides and views. | [D23](#source-d23), [D24](#source-d24), [D28](#source-d28) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | constructible | The documented Cons(value, Box<List>)/Nil construction has one next link per node; it is not a std singly-linked container. | [D6](#source-d6) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | LinkedList owns doubly linked nodes with end operations and append; nightly cursor APIs are not counted as stable. | [D1](#source-d1) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | third_party | intrusive-collections 0.10.3 embeds Link fields in user elements via adapters. Box/Rc or borrowed storage determines ownership; borrowed elements must outlive the list. External dependency and unsafe custom-adapter obligations remain. | [D29](#source-d29) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | third_party | im 15.1.0 Vector uses an RRB persistent representation; update(&self) returns a modified version while preserving the original. Structural sharing/copy-on-write requires Clone; retained versions retain storage, not deep-frozen element referents. | [D30](#source-d30), [D31](#source-d31) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | HashMap is hashing-based with no sorted traversal promise; BTreeMap traverses in key order. Expected hash costs differ from ordered-tree costs. | [D3](#source-d3) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | HashMap is hashing-based with no sorted traversal promise; BTreeMap traverses in key order. Expected hash costs differ from ordered-tree costs. | [D3](#source-d3) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | HashSet uses Eq plus consistent Hash; BTreeSet uses Ord and sorted traversal. Changing a stored key's equality/hash/order is a logic error, including through interior mutability. | [D36](#source-d36), [D37](#source-d37) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | VecDeque supports both ends; BinaryHeap exposes highest-priority removal. These are named standard collections, not linked-list synonyms. | [D3](#source-d3) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | VecDeque supports both ends; BinaryHeap exposes highest-priority removal. These are named standard collections, not linked-list synonyms. | [D3](#source-d3) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | language | Safe array/slice indexing checks bounds and panics on failure; get returns None instead. Unsafe get_unchecked out-of-bounds is UB even without dereferencing its result. | [D23](#source-d23), [D7](#source-d7) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | Borrowing iterators block conflicting structural mutation while their safe borrow remains live; iter_mut permits element mutation. Raw pointers have separate invalidation duties; Vec growth can invalidate them. | [D3](#source-d3), [D11](#source-d11), [D26](#source-d26) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | language | [expr; N] evaluates ordinary expr once then copies (Copy needed when N>1); const blocks/const-item paths evaluate per element, zero times at N=0. Ordinary expr still evaluates at N=0. | [D23](#source-d23) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | sort_unstable mutates without allocation, may reorder ties, and guarantees worst-case O(n log n). Panic preserves elements, not original order. | [D7](#source-d7) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | third_party | itertools 0.15.0 sorted eagerly collects and sorts iterator elements. Borrowed iteration leaves input order intact; cloned/copied iteration creates owned elements as requested. Allocation and Clone semantics are explicit, not deep-copy or streaming guarantees. | [D32](#source-d32), [D27](#source-d27) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | sort/by preserves ties, may allocate, and requires total ordering; invalid comparisons may panic or leave unspecified order. Float NaNs need an ordering such as total_cmp. | [D7](#source-d7) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | standard_library | sort_unstable mutates without allocation, may reorder ties, and guarantees worst-case O(n log n). Panic preserves elements, not original order. | [D7](#source-d7) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | sort_by_key may recompute keys; sort_by_cached_key uses temporary storage and at most one key call per element, in unspecified call order. | [D7](#source-d7) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | sort/by preserves ties, may allocate, and requires total ordering; invalid comparisons may panic or leave unspecified order. Float NaNs need an ordering such as total_cmp. | [D7](#source-d7) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | Iterator::find/position scans until the first predicate match and returns Some(value/index), otherwise None; the iterator is consumed through the match. | [D27](#source-d27) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | standard_library | binary_search is logarithmic on sorted input; duplicates may return any matching index, misses an insertion index. Unsorted input makes the result meaningless. | [D7](#source-d7) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | standard_library | partition_point finds a true/false boundary; sorted <key and <=key predicates yield lower/upper bounds. Input must already be partitioned. | [D7](#source-d7) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | Iterator::partition creates two collections; the inspected default implementation with Vec targets appends in traversal order and may allocate. Arbitrary Extend targets need separate order rules. In-place unstable partition_in_place remains nightly. | [D27](#source-d27), [D34](#source-d34) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | standard_library | Stable-channel API select_nth_unstable is in-place O(n): the nth value is positioned with <= and >= unsorted sides. It does not preserve tie order. Invalid index panics; nightly partial_sort_unstable is not included. | [D7](#source-d7) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | Vec::dedup/by/by_key compacts adjacent equal runs, retaining the first occurrence; separated repeats remain. Sorting first changes the meaning of first unless stable; this is not automatic global uniqueness. | [D26](#source-d26) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | [u8] and Vec<u8> permit arbitrary bytes; str/String represent UTF-8 text. from_utf8 validates a byte slice rather than reinterpreting arbitrary data as text. | [D38](#source-d38) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | standard_library | Safe str/String APIs maintain well-formed UTF-8, not normalization or grapheme invariants; unsafe construction must uphold that invariant. | [D38](#source-d38) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | standard_library | chars traverses Unicode scalar values; char_indices additionally gives byte offsets. Neither yields grapheme clusters. | [D38](#source-d38) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | third_party | unicode-segmentation 1.13.3 supplies graphemes(true) for borrowed extended UAX #29 clusters, with Unicode 17.0.0 tables. | [D46](#source-d46), [D47](#source-d47) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | third_party | unicode-normalization 0.1.25 explicitly supplies NFC/NFD/NFKC/NFKD iterators. Optional stream_safe may insert CGJ; storing UTF-8 alone normalizes nothing. | [D48](#source-d48) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | standard_library | format! captures named bindings or evaluates supplied argument expressions, e.g. format!("{x}", x = 1 + 2). Arbitrary Rust expressions are not parsed inside replacement braces. | [D39](#source-d39) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | fmt macros provide type-sensitive traits and width/precision, checking literal formats at compile time. Formatting is locale-independent; runtime formatter/writer callbacks can have effects and costs, while format! produces owned text. | [D39](#source-d39) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | third_party | regex 1.13.1 omits backreferences/lookaround. A search has documented O(m*n) cost; find_iter/captures_iter can be quadratic in input length. Runtime compilation can fail; pattern/output limits still need application policy. | [D49](#source-d49) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | standard_library | Integer to/from_be_bytes and le_bytes specify endian conversion; i32 input is exactly [u8;4]. Native-endian methods are target-dependent. These APIs do not serialize arbitrary Rust struct layout. | [D41](#source-d41) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | str ranges use byte offsets and require UTF-8 boundaries: get returns None for invalid bounds/boundaries; indexing panics. Scalar and grapheme positions require separate traversal. | [D38](#source-d38) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | str::find with a literal &str reports a byte offset or None. It searches the supplied text without implicit normalization or locale collation. | [D38](#source-d38) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | split yields borrowed substrings, retaining empty fields; an empty separator splits at scalar boundaries with empty ends. split_whitespace differs. Slice join on strings builds owned text; allocation costs are not measured. | [D38](#source-d38), [D7](#source-d7) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | from_str_radix accepts bases 2..36, sign and ASCII digits; malformed/overflow input is an error and invalid radix panics. Integer formatting/parsing can preserve values, not spelling. fmt is locale-independent; arbitrary float round-trip/NaN-payload guarantees are not established here. | [D41](#source-d41), [D39](#source-d39), [D43](#source-d43) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | third_party | ICU4X icu_collator 2.3.1 accepts locale preferences and strength. Reviewed icu_collator_data 2.3.0 identifies CLDR 48.2.1/ICU 78.1-rc data; an actual deployment must pin its chosen provider, not assume Unicode storage determines ordering. | [D52](#source-d52), [D53](#source-d53) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | third_party | encoding_rs 0.8.42 names WHATWG encodings. Decode can replace malformed input and flag errors or use no-replacement failure; encode uses numeric character references for unmappable input and flags loss. Streaming requires retained decoder state. | [D50](#source-d50) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | third_party | base64 0.23.1 selects alphabet/padding through engines: STANDARD and NO_PAD differ, and NO_PAD rejects padded input. Decoding returns errors; caller-buffer and allocating APIs have different storage requirements. | [D51](#source-d51) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | i8/i16/i32/i64/i128 are two's-complement; isize is pointer-sized. Width does not select checked versus wrapping operator behavior. | [D40](#source-d40), [D11](#source-d11) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | u8/u16/u32/u64/u128 and pointer-sized usize supply arithmetic and bitwise operations; ordinary overflowing arithmetic remains subject to Rust's checking mode. | [D40](#source-d40), [D11](#source-d11) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | standard_library | checked_add/sub/mul report overflow as None; strict_add always panics. Ordinary operator checks depend on -C overflow-checks/debug mode, with signed MIN/-1 division still checked. Overflow during required constant evaluation is a compile error. | [D41](#source-d41), [D11](#source-d11), [D44](#source-d44) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | standard_library | wrapping_add/sub/mul explicitly compute modular results independently of overflow-check flags. A build mode's unchecked ordinary operators are not a substitute for an explicit cross-build contract. | [D41](#source-d41), [D11](#source-d11) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | standard_library | saturating_add/sub/mul clamp integer results to the applicable minimum/maximum rather than reporting overflow or modular wrap. | [D41](#source-d41) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | third_party | num-bigint 0.5.1 supplies signed BigInt and unsigned BigUint with dynamically stored digits and arithmetic. Heap/time limits remain; no fixed-width or constant-time guarantee follows. | [D54](#source-d54) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | f32/f64 are IEEE binary32/binary64; ordinary arithmetic rounds ties-to-even with infinities, signed zero and NaNs. NaN payload/sign propagation is not a portable deterministic contract. | [D40](#source-d40), [D42](#source-d42) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | third_party | rust_decimal 1.43.0 uses a 96-bit coefficient and scale up to 28, not arbitrary precision. checked operations expose failure; round_dp uses ties-even while rescale can round midpoint-away-from-zero. | [D58](#source-d58) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | third_party | num-rational 0.4.2 BigRational supplies exact rational values using big-integer components, subject to resources. Reduced representation need not preserve the original pair; zero denominator/zero reciprocal panic. Fixed-width Ratio<T> is different. | [D55](#source-d55), [D56](#source-d56) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | third_party | num-complex 0.4.6 supplies Complex<T> Cartesian components and arithmetic. Component types control overflow, floating approximation and available operations; this is not a built-in complex primitive. | [D57](#source-d57) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | partial | std::simd exposes portable lanes only under nightly portable_simd; stable target-specific std::arch is a separate route. Scalar fallback and target-dependent subnormal behavior defeat blanket hardware-speed or identical-results assumptions. | [D45](#source-d45) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | Signed >> is arithmetic and unsigned >> logical. Negative or width-or-larger counts are overflow cases under operator checking. checked_shl takes an unsigned count and returns None for excessive counts, not for value bits shifted out; wrapping shifts explicitly mask counts. | [D11](#source-d11), [D41](#source-d41) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | f64 offers roots, powers, logs and trigonometry. sqrt has correctly rounded results and negative-input NaN; transcendental precision is unspecified and can vary by target/version/call. round and round_ties_even use distinct tie rules. | [D43](#source-d43) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | third_party | statrs 0.19.1 provides f64 mean, sample variance (N-1) and population variance (N). Empty mean/population variance or fewer than two sample observations yield NaN, as does NaN input; no universal numerical-error bound is supplied. | [D59](#source-d59) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Function items are first-class zero-sized values; function pointers and closure values can be stored, passed and returned. Capturing closures have their own environment-bearing types, not a uniform function-pointer representation. | [D4](#source-d4), [S1](../profiles/rust.md#source-s1) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Closure expressions define anonymous callable values. Parameter/result inference and capture analysis apply at the expression; a noncapturing, non-async closure can coerce to a matching function pointer. | [S1](../profiles/rust.md#source-s1) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Closures capture used places from their lexical environment by shared, unique-immutable or mutable borrow, or by value. Capture precision and the body's use determine the retained places; move requests by-value capture, including copying a reference rather than owning its referent. | [S1](../profiles/rust.md#source-s1) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | FnMut calls borrow the closure mutably and may mutate captured state; capture borrowing still enforces alias rules. Fn/FnMut classification follows body use, not merely move syntax; interior mutability can change state even through shared access, so Fn is not a purity or synchronization promise. | [S1](../profiles/rust.md#source-s1) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | An environment is part of the closure value and can move out of the defining call if every retained borrow remains valid. Moving owned captures permits escape without a mandatory heap box; move does not extend a borrowed referent's lifetime. Captured fields are dropped with their owning closure subject to ordinary drop rules. | [S1](../profiles/rust.md#source-s1), [S8](../profiles/rust.md#source-s8) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Typed Fn, FnMut and FnOnce bounds accept callable parameters; closure values can be returned with a suitable concrete/opaque or boxed interface. FnOnce's consume_with_relish example invokes a supplied closure through its declared argument/result contract, not a dynamic arity check. 2026-10-12 recheck: async closures implement AsyncFn/AsyncFnMut/AsyncFnOnce analogously (a lending async closure implements only AsyncFnOnce/FnOnce), and the Reference lists the AsyncFn* traits as not dyn-compatible. | [S1](../profiles/rust.md#source-s1), [D60](#source-d60), [S2](../profiles/rust.md#source-s2) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | third_party | partial_application 0.2.1 partial!(foo => 2, _) generates a closure supplying the fixed expression and forwarding the remaining argument. Bound expressions are inserted in the call, not necessarily evaluated at wrapper creation; move selects owning capture. This is a macro construction, not a built-in currying rule. | [D61](#source-d61) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | language | FnOnce uses a by-value receiver: a closure that moves out a non-Copy capture cannot be invoked again through that consumed value. Fn/FnMut also implement FnOnce, and Copy/Clone values may have other callable copies; the bound neither guarantees exactly one invocation nor globally deduplicates an operation. | [S1](../profiles/rust.md#source-s1), [D60](#source-d60) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | partial | corosensei 0.3.4 supplies delimited stackful suspension: Yielder::suspend saves the coroutine's current stack and resume(&mut self, input) continues it. Resumptions advance one live state, not clonable multi-shot snapshots or arbitrary caller-stack call/cc. Coroutine::new/with_stack require 'static captures; Coroutine is not Send, and resuming after completion panics. | [D62](#source-d62), [D63](#source-d63) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | Iterator::next(&mut self) returns Option<Item>. None marks an exhausted step, but the base trait permits later Some; fuse() supplies permanent exhaustion. Neither that adapter nor FusedIterator means optimization of a pipeline. | [D27](#source-d27) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | third_party | corosensei 0.3.4 runs a closure on a separate stack, returning successive Yield values to resume calls and finally Return; supported targets and stack/unwind features constrain use. async-stream 0.3.6 instead expands stream! yield sites into await-based suspension without unstable features. | [D62](#source-d62), [D63](#source-d63), [D64](#source-d64) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | Map and Filter retain their source and callback and perform work on consumption, not when the adapter is created. They do not cache results for repeated traversals; eagerness and allocation of a terminal collect depend on the chosen collection. | [D27](#source-d27), [D67](#source-d67), [D68](#source-d68) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | third_party | The inspected comprende 1.0.0 API documents c![expression for pattern in input if predicate] vector comprehensions, map forms and nested for/if clauses evaluated left-to-right. This is external macro syntax constructing a collection, not a Rust core expression form or a lazy/parallel guarantee; full source retrieval was unavailable. | [D66](#source-d66) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | third_party | futures-core 0.3.34 Stream::poll_next uses Pin<&mut Self> and a task Context to return Pending, Ready(Some(item)) or Ready(None); pending implementations arrange wakeup. After None, further polling is not generally valid; fuse is needed for a repeatable termination contract. async-stream shows next().await consuming a pinned stream. | [D65](#source-d65), [D64](#source-d64) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | partial | Leaving an owned iterator's drop scope drops its stored resources; breaking iteration over a borrowed iterator need not destroy the underlying value, and Iterator has no universal close hook. Forget/abort can skip destructors. corosensei unwinds a suspended stack on Drop only with its unwind feature enabled (default) and compilation with -C panic=unwind, aborting if forced unwind fails; dropping a suspended coroutine without both conditions aborts. Dropping a stream is not a promise to run its async body to completion. | [S8](../profiles/rust.md#source-s8), [D62](#source-d62), [D63](#source-d63), [D65](#source-d65) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | partial | In the inspected std 1.99.0 Map/Filter implementation, fold/try_fold compose callbacks and delegate to the source fold, avoiding intermediate collections and per-adapter next traversal for that path. The Book documents optimization toward hand-written loops, not guaranteed elimination of every adapter/allocation for every compiler setting or boxed iterator. | [D67](#source-d67), [D68](#source-d68), [D73](#source-d73) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Iterator::map is lazy and transforms each item as demanded in the consumer's traversal direction; rev can reverse source visitation while callback side effects still occur per visit. Map stores source/callback without a result collection; collect chooses final allocation, and callback work may itself allocate or panic. | [D27](#source-d27), [D67](#source-d67) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Iterator::filter is lazy: forward next searches successive source items with FnMut(&Item), yielding those accepted and possibly testing many items for one result. Reverse traversal is supported when the source is double-ended and changes predicate order. No filtered collection is materialized by Filter itself. | [D27](#source-d27), [D68](#source-d68) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | fold consumes in forward order with an explicit initial accumulator, left-associatively; an empty iterator returns that initial value. rfold on a double-ended iterator is the rightward alternative. This sequential contract does not authorize parallel reassociation, and an infinite input need not terminate. | [D27](#source-d27) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | third_party | Bon v3 #[builder] turns a function into a named-setter builder, e.g. greet().name(value).level(value).call(). Setters identify parameters by name and may be ordered independently; this is generated method chaining, not language-level keyword arguments. | [D69](#source-d69) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | third_party | Bon v3 generates function builders with #[builder(default)] or default = expression. An omitted value is computed lazily in the finishing call()/build(); declaration order permits defaults to refer to earlier members. These are generated builder semantics, not defaults substituted by ordinary Rust call syntax. | [D69](#source-d69), [D70](#source-d70) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | partial | Rust's documented C-family extern variadic calls accept a varying tail of ABI arguments, without a homogeneous slice-type contract. Wrong argument counts/types may cause undefined behavior; even a safe extern qualifier is restricted to functions that never access that tail. This does not establish a safe general variadic Rust callable or qualify every target ABI. 2026-10-12 update: Rust 1.99.0 (2026-10-01) also stabilizes defining C-ABI ("C"/"C-unwind") variadic functions whose `...` parameter has type VaList, so Rust code can now implement, not only call, C variadics. This remains a foreign-ABI facility, not a typed homogeneous Rust variadic parameter. | [D72](#source-d72), [D184](#source-d184) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | partial | FnOnce::call_once(self, args: Args) exposes tuple-supplied arguments through the experimental fn_traits API; the current std docs explicitly mark direct use nightly-only. This is a concrete gated tuple-call interface, not stable ordinary-call spreading of arbitrary tuples or slices. | [D60](#source-d60) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | partial | Bon v3's generated builder requires ordinary required members to be provided through named setter methods before finishing; #[builder(start_fn)] or finish_fn instead selects positional members. This gives a declaration-controlled named-only builder interface, not a keyword-only parameter category in native Rust calls. | [D69](#source-d69), [D71](#source-d71) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | language | Rust functions return one value of their output type; a heterogeneous tuple such as (u32, String, String) is the documented multiple-result convention and can be destructured or field-indexed. Bon's function example demonstrates the tuple return; it is not a distinct multi-value calling form. | [D4](#source-d4), [D19](#source-d19), [D70](#source-d70) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | partial | Structs/enums plus impl blocks package state and receiver behavior; the Book's private-field AveragedCollection is a concrete encapsulated object. Rust has no class/base-class construct: trait defaults reuse behavior without inheriting another struct's fields. | [D74](#source-d74), [D75](#source-d75) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | For ordinary struct construction, all fields must be initialized; new is an ordinary associated-function convention. TryFrom's GreaterThanZero example rejects invalid input with Result before returning the value. Ordinary scope exit drops initialized owned fields/locals; this is not transactional rollback of external effects or an abort-cleanup guarantee. | [D83](#source-d83), [D93](#source-d93), [S8](../profiles/rust.md#source-s8) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Fields can remain private while the containing type and selected methods are public; pub(crate), pub(super) and pub(in path) restrict access by module scope. Public type visibility does not expose private fields or authorize external struct-literal construction. | [D74](#source-d74), [D92](#source-d92) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | constructible | The API Guidelines' public MyTransformResult newtype has a private iterator field and implements Iterator by forwarding next. Clients use the public abstraction without naming or constructing its internal iterator representation; this is an inspected wrapper construction, not secrecy from unsafe memory inspection. | [D84](#source-d84) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | Non-Copy assignment/pass transfers ownership and prevents subsequent use of the moved binding. Copy duplicates bits only for eligible types; copied shared references still alias. Explicit Clone may duplicate owned buffers or share resources according to its implementation, so assignment is not universal deep copying. | [D81](#source-d81) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | standard_library | std::ptr::eq compares addresses rather than referents' PartialEq values. This is identity of the addressed storage, not a stable object ID across moves; wide pointers also compare metadata, and trait-object pointer equality can mislead because vtables may be duplicated or deduplicated. | [D80](#source-d80) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Struct fields contain other values; the Book's AveragedCollection contains a Vec and a cached average. Containment neither grants the enclosing type its field type's methods nor establishes a subtype relationship. | [D74](#source-d74) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Inherent and trait impls define receiver methods. Method calls search autoderef/autoref receiver candidates, then inherent and visible trait candidates under the documented order; ambiguity requires disambiguation, and the selected receiver must still satisfy borrowing and other validity checks. | [D75](#source-d75), [D77](#source-d77) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | partial | Field expressions can invoke user-defined Deref/DerefMut while locating an accessible field, so limited field-like access can run behavior. The result remains a field place of the dereferenced value; this is not a general per-field computed getter/setter declaration. | [D76](#source-d76) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | language | An impl block is separate from the type declaration. Inherent impls require the type's defining crate; a local extension trait can instead be implemented for a foreign type under the orphan rule, with the trait visible for method lookup. Competing visible traits may require qualified calls. | [D75](#source-d75), [D77](#source-d77) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | Implemented std::ops traits select behavior for the corresponding operators, such as Add for Point. Only designated operators are overloadable: assignment itself and short-circuit &&/\|\| are not, and new operators cannot be introduced. By-value signatures can consume operands; reference implementations are separate choices. | [D78](#source-d78) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | partial | Same-named trait/inherent methods participate in receiver-driven lookup with autoderef/autoref and trait bounds; this is not general free-function overloading by argument list. Lookup can select an &self trait candidate before an &mut self inherent candidate, and unresolved multiple candidates are errors rather than arbitrary winners. | [D77](#source-d77) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | third_party | double-dyn 0.1.1 generates double dispatch over two borrowed trait-object arguments. Its documented macro requires all definitions/implementations together and each prototype method in every impl; no generic methods, blanket impls or owned dispatch arguments are supported. This is a bounded external macro mechanism, not native multimethod dispatch. | [D85](#source-d85) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | language | Index/IndexMut supply custom indexing: immutable indexing dereferences index's returned reference; mutable indexing uses index_mut. The BalanceSide example maps a user enum index to separate stored fields. The API returns places, not an unrestricted setter callback, and implementors may panic for invalid indices. | [D79](#source-d79) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Traits declare required functions and associated items separately from impls. Each trait has Self and can have additional parameters and bounds; an impl must supply required items. A generic trait abstraction need not be dyn-compatible or usable as a runtime trait object. | [S2](../profiles/rust.md#source-s2), [D75](#source-d75) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | absent | For ordinary user traits, matching inherent method names/signatures does not establish conformance: the Reference specifies separate trait implementations for types, with required items checked there. This core conclusion does not exclude compiler-provided auto traits, derived impl generation or explicit adapters. | [S2](../profiles/rust.md#source-s2), [D75](#source-d75) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | A trait function with a body supplies the default when an impl does not replace it; required functions have no body. Supertrait bounds make their operations available to defaults, but a subtrait does not itself implement the supertrait for a type or inherit storage. | [S2](../profiles/rust.md#source-s2), [D75](#source-d75) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | language | Trait impls may be separate from both declarations, but orphan/coherence rules apply: the trait must be local or a qualifying local type must appear with the prescribed uncovered-parameter restrictions. A foreign trait on an arbitrary foreign type is rejected; a local newtype changes the represented type rather than globally patching it. | [D75](#source-d75) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | language | Generic trait bounds provide checked evidence permitting trait operations, and trait implementations select the applicable behavior; the Reference's Seq<T> implementations illustrate parameterized selection. This is dictionary-like source-level evidence, not a promise of an exposed dictionary representation, dynamic dispatch or a particular monomorphization ABI. | [S2](../profiles/rust.md#source-s2), [D75](#source-d75) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | Overlapping trait impls and impls failing orphan rules are incoherent. The rules constrain cross-crate implementation ownership and intersections; they do not prevent two different traits from having the same method name, which can still require qualified call syntax. | [D75](#source-d75), [D77](#source-d77) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | tooling | Verus's trait guide expresses a Distance metric through spec functions and proof obligations for identity, symmetry and triangle inequality. Trait impls inherit requires/ensures, cannot add preconditions, and can strengthen postconditions. This resolves the earlier gap within Verus's separately verified Rust subset, not ordinary rustc signature checking or an audited proof of every external assumption. | [D86](#source-d86) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | A dyn-compatible trait object carries a data pointer and vtable behind a pointer/reference; calls choose the underlying implementation at runtime. Generic methods and other dyn-incompatible items restrict this surface. Borrowed trait objects need not allocate; Box ownership is a separate storage choice. | [D91](#source-d91), [S2](../profiles/rust.md#source-s2) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | Different concrete implementors can be used through one dyn trait-object interface, hiding their concrete type from the caller while retaining checked operations and lifetime bounds. The object is unsized and accessed through a pointer; only one non-auto base trait is allowed, with dyn-compatibility restrictions. | [D91](#source-d91), [S2](../profiles/rust.md#source-s2) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | third_party | libloading 0.9.0 Library::new loads a shared library after startup on its supported Unix/Windows platforms and returns a Result. Loading runs initialization code; typed symbol retrieval is unsafe because callers must establish the correct ABI/signature. Library close can fail or be ineffective, and Drop ignores close errors. | [D87](#source-d87) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | third_party | abi_stable 0.11.3 supplies an explicit Rust-to-Rust FFI plugin boundary using StableAbi layouts, ffi-safe interfaces and RootModule loading checks. It diagnoses incompatible versions/layouts and initialization failures; this is its restricted API/type contract, not Rust's native ABI. The crate explicitly does not support unloading. | [D88](#source-d88), [D89](#source-d89) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | standard_library | Any provides is and downcast_ref/downcast_mut, returning Option for checked concrete-type recovery. Any requires 'static types, excluding values containing non-'static references. This does not supply arbitrary trait-to-trait conversion; unchecked downcasts have a different unsafe contract. | [D82](#source-d82) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | partial | hot-lib-reloader 0.8.2 watches/reloads a dynamic library and documents host-owned state plus reload events for explicit serialization. Signature changes may crash and layout changes may cause undefined behavior; globals and TypeIds can change. No arbitrary live-value migration or existing-stack-frame replacement guarantee was established from the inspected API. | [D90](#source-d90) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | partial | Rust does not let a struct inherit another struct's fields and methods as a base class. Trait defaults provide the Book's documented limited alternative for sharing behavior, without a class-subobject relationship or inherited storage. | [D74](#source-d74), [S2](../profiles/rust.md#source-s2) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | A type may implement multiple traits and use their default bodies, but this is not multiple base-class/storage inheritance. Same-named operations from different traits can be ambiguous and need qualified calls; supertrait requirements do not automatically provide implementations. | [D74](#source-d74), [S2](../profiles/rust.md#source-s2), [D77](#source-d77) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | partial | A trait impl can replace a default body while satisfying that trait's required signature/bounds. This is interface-default replacement, not a subclass overriding inherited class state or an impl specializing an overlapping blanket impl; ordinary coherence restrictions remain. | [S2](../profiles/rust.md#source-s2), [D75](#source-d75) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | partial | Default trait methods can compose reusable behavior using required self/supertrait operations, as in the Reference's Circle/Shape example. Multiple such traits can be implemented, but there is no inherited field bundle or automatic conflict linearization; callers may need trait qualification. | [S2](../profiles/rust.md#source-s2), [D77](#source-d77) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | constructible | The API Guidelines' MyTransformResult wrapper implements Iterator::next by forwarding to its private iterator field. This is explicit documented delegation with a checked return type; it does not automatically forward every method or alter coherence rules. | [D84](#source-d84) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | constructible | The API Guidelines seal a public trait with a supertrait inside an inaccessible module and explicit permitted impls. External crates cannot implement the sealing trait, limiting extension to the defining crate's chosen types. That crate can later change the set; this is not an exhaustive-match promise for dyn values. | [D84](#source-d84) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Structs, enums, unions, traits and aliases can have type, lifetime and restricted const parameters. The Reference's Ref<'a,T> and InnerArray<T,const N:usize> provide concrete type constructors; bounds and well-formedness still apply. | [S3](../profiles/rust.md#source-s3) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Functions declare type/lifetime/const parameters and can use bounded operations in their bodies. Parameters belong to that item's scope and are not implicitly inherited by nested item definitions. | [S3](../profiles/rust.md#source-s3), [D97](#source-d97) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | The inferred type _ asks the compiler to solve surrounding constraints, including generic argument positions; unconstrained cases need annotations. The Reference prohibits _ in item signatures, so local inference does not remove public type contracts. | [D96](#source-d96), [S3](../profiles/rust.md#source-s3) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | In the documented core scope, polymorphic item signatures are not synthesized by global principal-type generalization: generic parameters are declared and the inferred type _ is forbidden in item signatures. Local inference within a declared generic contract is a different facility. | [D96](#source-d96), [S3](../profiles/rust.md#source-s3) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Trait and lifetime bounds plus where clauses constrain admissible arguments and enable required methods and associated types in generic bodies. Bounds are checked at their documented definition/use points; they are not proofs of arbitrary semantic laws. | [D97](#source-d97) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | language | Const generics accept the listed integer types, bool and char, with constant-expression arguments or inferred consts. Stable Reference rules require standalone parameters in type/array-repeat positions, rejecting N+1 there; ordinary runtime variables and arbitrary value types are not const parameters. 2026-10-12 recheck: an inferred const `_` may stand for a const argument (e.g. [0; _]) but not inside braces or in item signatures; const-parameter arithmetic such as {N + 1} in types remains rejected on stable. | [S3](../profiles/rust.md#source-s3) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | language | Subtyping is restricted to lifetimes and higher-ranked lifetimes. Shared references are covariant; mutable references are invariant in the referent type, and function inputs/outputs have contra-/covariance. Composite variance follows field positions; conflicting uses make a parameter invariant. | [D94](#source-d94) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | partial | rustc's documented backend monomorphizes needed generic instances, but that implementation description is not a speed, code-size or stable ABI guarantee. Explicit overlapping-impl specialization remains an Unstable Book feature; stable impl coherence otherwise rejects overlaps. | [D100](#source-d100), [D99](#source-d99), [D75](#source-d75) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Structs, enums and unions are nominal types; giving two declarations the same fields does not identify their types. This differs from aliases and structural tuple/array type constructors. | [D95](#source-d95) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | The Reference distinguishes structural types such as tuples and arrays from nominal structs/enums/unions. Structural composite types can match by their component types, but an unrelated struct's matching fields or methods do not establish nominal identity or an ordinary trait implementation. | [D95](#source-d95), [D75](#source-d75) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | third_party | Frunk 0.5.0 Coprod!(A,B,...) denotes a recursively tagged generic coproduct without declaring a new user enum. inject selects a member by type; absent members are rejected and duplicate types make inferred injection ambiguous. It is a library sum encoding, not native untagged union subtyping. | [D110](#source-d110) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | language | A generic bound such as T:A+B requires both traits, and lifetime bounds can be combined with them. This is simultaneous constraint evidence; it does not imply arbitrary intersection-value syntax or erase the restrictions on runtime trait objects. | [D97](#source-d97) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | standard_library | Option<T> distinguishes None from Some(T), with pattern matching and checked accessors. unwrap on None panics. This explicit optional wrapper is separate from raw-pointer validity and does not make all pointer-like values non-null. | [D111](#source-d111), [D20](#source-d20) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | partial | match patterns and guards introduce arm-local bindings to selected variant payloads; Any::downcast_ref yields an Option<&T> after a runtime type check. The original scrutinee does not globally acquire a different nominal type, and failed guards do not commit a by-value move. | [D20](#source-d20), [D82](#source-d82) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | partial | Any supplies a bounded dynamic-value island inside static Rust: 'static values can be tested/downcast with checked Option results. It does not allow arbitrary dynamically typed operations or gradual annotation erasure; unsafe unchecked downcasts are a separate contract. | [D82](#source-d82) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | partial | Frunk's generic CoproductSubsetter/subset abstracts over alternatives and returns either the requested subset or its statically typed Remainder. The inspected example extracts (C,A) from (A,B,C,D) while retaining (B,D); this is an encoded alternative-row mechanism, not native open-record syntax. | [D110](#source-d110) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | language | Traits declare associated type signatures and impls choose definitions, accessed through <Type as Trait>::Assoc. They can have generic parameters and required where clauses; the stable Reference disallows definitions in inherent impls and associated-type defaults in traits. | [D98](#source-d98) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | partial | typewit 1.15.2 provides witness enums whose variants carry TypeEq<T,Concrete>; matching the witness permits checked conversion of T to that concrete type. This is a documented GADT-like equality-witness encoding over a finite selected set, not native enum constructors with automatic parameter refinement. | [D102](#source-d102) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | partial | Generic associated types support the documented PointerFamily encoding, abstracting over Rc<T> versus Arc<T> through a selected family type. Current associated-item rules permit type/lifetime/const parameters; the RFC does not provide unrestricted first-class constructor bounds or type-quantified HRTBs. | [D98](#source-d98), [D101](#source-d101) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | partial | for<'a> bounds and higher-ranked function pointers/trait objects permit callable values valid for every selected lifetime, as call_on_ref_zero demonstrates. This qualifies lifetime-rank polymorphism, not arbitrary for<T> first-class type-polymorphic functions. | [D97](#source-d97), [D94](#source-d94) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | partial | Flux's separate checker indexes refined RVec types by logical lengths and specifies zeros(n:usize)->RVec<i32>[n], relating the return to an ordinary argument. This is restricted refinement-index checking, not general dependent Rust; the opaque vector API uses explicitly trusted specifications. | [D103](#source-d103) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | tooling | Flux annotates values/types with logical indices and predicates, such as a non-empty RVec required for pop. The tutorial rejects a third pop after two pushes; trusted opaque wrappers are assumed, not verified. No claim extends this external checker to arbitrary Rust, unsafe bodies or all runtime failure modes. | [D103](#source-d103) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | language | Associated type definitions and generic associated types compute selected result types through impl selection, e.g. <T as Trait>::Assoc<...>. Bounds, coherence and required where clauses constrain reduction; it is not unrestricted runtime evaluation in the type checker. | [D98](#source-d98), [S3](../profiles/rust.md#source-s3), [D75](#source-d75) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | linear_type 0.8.0 explicitly uses must_use plus a drop panic and says stable Rust cannot detect all dropping statically; its drop_unchecked feature can disable enforcement. Dialectic also documents runtime SessionIncomplete cases. Neither route established an exact-once static contract distinct from affine use; B6 needs a pinned rejection witness. | [D109](#source-d109), [D108](#source-d108) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | tooling | Verus proof functions and proof blocks carry requires/ensures and reusable lemmas, then erase ghost code before execution. Checked results depend on Verus's verifier/solver pipeline and declared assumptions; assume and external_body specifications enter the trusted boundary. This is not ordinary rustc proof-term checking or an independently audited small kernel. | [D104](#source-d104), [D105](#source-d105) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | tooling | Verus requires decreases for recursive spec/proof functions. Its exec decreases check is explicitly a lightweight lint assuming callees terminate, not whole-program totality, and exec_allows_no_decreases_clause disables it. Trusted assumptions and external functions remain distinct from proved termination. | [D106](#source-d106), [D107](#source-d107), [D105](#source-d105) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | third_party | Dialectic 0.4.1 Chan<S,Tx,Rx> consumes a channel state and returns the next state through typed send/receive/choice methods, with transport errors explicit. call/split can report SessionIncomplete when continuations drop or retain endpoints incorrectly. Protocol sequencing is not guaranteed completion, deadlock freedom or reliable delivery. | [D108](#source-d108) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | mod declares named containers in a crate's module tree, inline or loaded from source files. Nesting and paths organize items; a source-file module is not by itself a separately linked crate or initialized runtime object. | [S9](../profiles/rust.md#source-s9) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Items are private by default with pub and pub(crate)/pub(super)/pub(in path) restrictions. Public re-exports can expose accessible items through a different path, but visibility is not proof of capability confinement. | [D92](#source-d92), [D113](#source-d113) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Modules provide qualified paths, while Rust also separates type, value, macro, lifetime and label namespaces. use creates local aliases and pub use re-exports names; duplicate bindings and ambiguous/cyclic re-export resolution are compile-time errors. | [S9](../profiles/rust.md#source-s9), [D112](#source-d112), [D113](#source-d113) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | tooling | rustc emits rlib artifacts containing metadata used by downstream compilation/linkage; generic instantiations may still be generated in a consumer crate. This qualifies crate-level separate compilation, not independent compilation of every mod file or stable cross-toolchain metadata/ABI. | [D114](#source-d114), [D100](#source-d100) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | The module-tree and generic-associated-type family routes were inspected. PointerFamily constructs parameterized values/types, not an inspected module-valued functor with independently checked module parameters. B3/B9 should retain explicit traits/crates until a concrete module-construction witness is qualified. | [S9](../profiles/rust.md#source-s9), [D101](#source-d101) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | Module trees and use-declaration resolution were inspected; cyclic re-export redirections are explicitly errors. Those rules do not establish the complete requested contract for cyclic module dependencies plus initialization. B9 must distinguish intra-crate cross-references, re-export cycles and crate dependency cycles before relying on a recursive-module design. | [S9](../profiles/rust.md#source-s9), [D113](#source-d113) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | partial | External blocks declare functions/statics implemented outside the current crate, permitting separate interface declarations at an ABI boundary. The Reference calls these unchecked imports: declarations do not verify the foreign implementation. This is not an ML-style checked signature file for an arbitrary native Rust module. | [D72](#source-d72) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | language | Checked Rust moves non-Copy owned values, rejecting subsequent use of a moved binding. Copy values instead duplicate. This is at-most-once usable ownership, not mandatory consumption: leaks and deliberate destructor suppression remain possible. | [D115](#source-d115), [D81](#source-d81), [S8](../profiles/rust.md#source-s8) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | language | Assignment or a by-value call transfers a non-Copy String, making the old binding unavailable until reinitialized. Copy types are the explicit exception. Moving ownership need not copy the heap payload and does not itself grant concurrent access. | [D115](#source-d115), [D81](#source-d81) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | language | Multiple shared borrows are permitted while conflicting mutable access is excluded, with borrow extent ending at last use where checked. This is not deep immutability: UnsafeCell-based abstractions can permit controlled interior mutation without relaxing race or exclusive-reference obligations. | [D116](#source-d116), [D117](#source-d117) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | language | An &mut borrow prevents conflicting mutable or shared accesses while it is in use; the Book demonstrates compiler rejection and last-use lifetimes. Interior mutability does not license aliasing live &mut references. Unsafe operations must preserve these conditions themselves. | [D116](#source-d116), [D117](#source-d117) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | language | Borrow checking rejects a reference returned to a local String that is about to be destroyed; references must remain within their referent's valid lifetime. Returning the owned String instead transfers ownership. Raw-pointer FFI and unsafe code must establish validity separately. | [D116](#source-d116), [D118](#source-d118), [S5](../profiles/rust.md#source-s5) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | third_party | bumpalo 3.20.3 allocates in arena chunks and reclaims them together on reset/drop; arena-backed collections borrow the arena. Individual frees are not supplied and bulk reset does not run stored Drop implementations. The optional boxed wrapper runs its value's destructor, not individual arena deallocation. | [D120](#source-d120) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Copy permits implicit bitwise duplication; implementation requires Copy components and is incompatible with Drop. Deriving Copy can impose generic parameter bounds. Shared references are Copy even to non-Copy data, but mutable references are not; Clone is an explicit potentially arbitrary operation. | [D81](#source-d81) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | language | Passing &mut String in the documented change example mutates the caller's String directly. The caller explicitly grants mutable access under borrow rules; this is reference-based mutation, not an implicit copy-in/copy-out parameter convention. | [D116](#source-d116) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | language | Shared references restrict mutation except through UnsafeCell; mutable references require exclusive usable access. UnsafeCell relaxes shared immutability, not mutable uniqueness or data-race rules. The library explicitly cautions that the precise unsafe alias model is not fully settled. | [D116](#source-d116), [D117](#source-d117) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | language | Exiting a drop scope destroys initialized locals/temporaries; partial initialization drops only initialized components. Unwinding follows drop scopes, but safe forget/ManuallyDrop, leaks, process exit and panic-abort defeat universal destruction. Resource safety must tolerate destructors not running. | [S8](../profiles/rust.md#source-s8) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | third_party | scopeguard 1.2.0 supplies defer! and guard closures that execute on ordinary scope exit and panic unwinding. Panic-abort bypasses this mechanism. The documented file guard attempts sync_all but discards its error, so registration is not a successful-release or durability guarantee. | [D121](#source-d121) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | third_party | scopeguard's concrete guard/defer! mechanisms run a closure after either ordinary exit or panic unwinding. This provides the cleanup behavior without a finally keyword; panic-abort and leaked/suppressed guards are outside the ordinary drop-path guarantee. | [D121](#source-d121), [S8](../profiles/rust.md#source-s8) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | User types implement Drop to pair a resource with its owner's drop scope; initialized fields are then destroyed according to the Reference. scopeguard's owned-file example supplies a concrete library wrapper. Suppressed drops/abort remain possible, and the example's ignored sync error is not successful cleanup. | [S8](../profiles/rust.md#source-s8), [D121](#source-d121) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | Drop returns no Result. Its documentation warns that panicking during an existing unwind will likely abort; it recommends avoiding destructor panics and says a value is considered dropped even when its destructor panics. No automatic suppressed-error collection follows from Drop. | [D122](#source-d122), [S8](../profiles/rust.md#source-s8) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | Nightly-only AsyncDrop documents suspension and delaying deallocation until drop completes, but its inspected page does not establish cancellation/masking of suspended cleanup. Tokio cancellation documents synchronous local destructors instead. A pinned implementation and interrupted-async-drop contract remain needed before qualifying the full question. | [D124](#source-d124), [D123](#source-d123) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | third_party | Tokio 1.53.2 abort requests cancellation at a yield and runs local destructors when the task is dropped. Awaiting its JoinHandle establishes cleanup completion; abort alone does not. Completion can win the race, and an already-started spawn_blocking task cannot be aborted. This does not promise suspending Drop. | [D123](#source-d123) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | third_party | gc 0.5.1 documents a thread-local tracing Gc<T> provider with Trace/Finalize and a mark-and-sweep implementation. It is not Rust's mandatory runtime; tracing completeness and provider restrictions matter, and the inspected provider is not a concurrent cross-thread collector. | [D125](#source-d125), [D126](#source-d126) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | standard_library | Rc clones share a non-atomic count and drop the value when the last strong owner disappears. Arc supplies atomic counts on supported targets, but needs appropriate payload Send/Sync and mutation discipline. Strong cycles can retain allocations; counting is not cycle collection. | [D128](#source-d128), [D129](#source-d129) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | third_party | gc 0.5.1's thread-local tracing provider uses mark-and-sweep; its README constructs a cycle through GcCell, which does not rely on a strong-count reaching zero. Correct Trace implementations are essential. Ordinary Rc strong cycles are not reclaimed merely by reference counting. | [D125](#source-d125), [D126](#source-d126), [D128](#source-d128) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | standard_library | Rc::downgrade produces Weak, which does not keep the inner value alive. upgrade returns None after that value is dropped, although weak pointers retain its backing allocation. Weak edges can break ownership cycles; they do not make an all-strong cycle collectible. | [D128](#source-d128) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | third_party | The gc provider supplies Finalize separately from ordinary Drop. Its guidance allows finalization without immediate destruction because another finalizer can resurrect a cycle, and warns against dereferencing Gc/GcCell from Drop during sweep. This is not deterministic resource release or a bounded finalization deadline. | [D125](#source-d125), [D126](#source-d126) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | third_party | gc 0.5.1 exposes force_collect to trigger collection on the current thread. That is an explicit collection control for this provider, not a documented heap cap or pause-time guarantee; no such quantitative bounds were established by the inspected API/README. | [D125](#source-d125), [D126](#source-d126) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | standard_library | Pin restricts moving the pointee through safe interfaces unless it is Unpin; unsafe construction must uphold the address-stability contract. Pin<Box<T>> carries ownership, whereas Pin<&mut T> borrows it, so pinning is distinct from independent keep-alive. Moving the pointer itself is permitted. | [D127](#source-d127) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | *const T and *mut T can represent addresses without reference liveness guarantees. Copying or dropping a raw pointer does not manage its pointee, and dereferencing is unsafe and requires validity/alignment/aliasing obligations. Conversion to a raw pointer does not extend allocation lifetime. | [D118](#source-d118) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | language | repr(C) specifies a target C-compatible struct offset/alignment algorithm; repr(align), repr(packed) and transparent representation address other layout needs. Packed alone does not fix field order, and creating misaligned references is invalid. Representation does not make arbitrary fields FFI-safe or establish a universal binary ABI. | [D132](#source-d132), [S5](../profiles/rust.md#source-s5) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | extern ABI declarations and explicit C-compatible interfaces call foreign code, but callers must establish valid layouts, pointers and lifetimes. Nomicon distinguishes C from C-unwind: Rust panic across a non-unwinding boundary aborts, while a foreign exception entering Rust there is undefined behavior. This is not cross-toolchain ABI stability. | [S5](../profiles/rust.md#source-s5), [D132](#source-d132) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | language | Nomicon demonstrates extern C callback registration with a target/context pointer. If foreign code retains it, the target must remain valid and destruction must unregister and ensure no later callback; callbacks from foreign threads additionally require synchronization. An ABI-compatible function pointer alone does not solve retained lifetime or unwinding. | [S5](../profiles/rust.md#source-s5) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | language | asm! embeds target instructions with explicit input/output registers, clobber-related constraints and options. The Reference requires preserved undeclared outputs and forbids unwinding from the assembly; compiler acceptance does not validate all architectural behavior. Incorrect operands/options or instruction behavior can make the program undefined. | [D133](#source-d133) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | std::sync::atomic supplies load/store, compare-exchange and read-modify-write operations with Relaxed, Acquire, Release, AcqRel or SeqCst ordering where applicable. The model derives from C++20 without consume, with Rust access-based adjustments. Unsynchronized conflicting accesses are undefined when at least one access is non-atomic; unsynchronized conflicting atomic accesses also may not partially overlap. Target support and ordering restrictions apply. | [D130](#source-d130), [D135](#source-d135) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | standard_library | read_volatile expresses externally observable device reads, including documented MMIO addresses outside Rust allocations under alignment, non-trapping and hardware-side-effect conditions. Within allocations normal validity rules apply. Volatile accesses are neither atomic nor thread synchronization and do not replace an inter-thread memory protocol. | [D131](#source-d131) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | language | #![no_std] selects core-based execution without the hosted standard library; the Embedded Book describes firmware without an OS and application-provided startup. Target support, entry/panic behavior and any allocation services must be arranged separately; this does not promise every std-dependent crate runs freestanding. | [D134](#source-d134) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | language | unsafe functions declare caller obligations and unsafe blocks mark where otherwise forbidden operations are justified; unsafe_op_in_unsafe_fn controls implicit body treatment. These boundaries document and localize unsafe reasoning, not prove it, sandbox hardware/FFI, or authorize external effects. | [D119](#source-d119), [S5](../profiles/rust.md#source-s5) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | Option<T> explicitly distinguishes None from Some(T); callers can pattern-match or use checked combinators. Absence is represented in the type, without claiming that choosing a panicking extraction method is statically forbidden. | [D111](#source-d111) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | Result<T,E> distinguishes Ok(T) and Err(E), allowing a concrete error type. Its must_use diagnostic is a warning, not mandatory recovery; a caller can deliberately discard the value or choose a panicking extraction. | [D137](#source-d137) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | standard_library | For this question's nonlocal-transfer meaning, catch_unwind catches an unwinding panic and returns its payload after stack unwinding. UnwindSafe expresses the boundary and AssertUnwindSafe can override it. Aborting panics are not caught; foreign unwind and dropping the caught payload have additional hazards. | [D139](#source-d139) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Rust's documented core model has typed Result returns, not checked declarations of propagated exception families. Panic interception accepts an untyped payload rather than a statically enumerated throws contract; this absence claim is limited to core Rust, not all tools or libraries. | [D136](#source-d136), [D139](#source-d139) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | The ? operator in the Result example forwards an error by returning early while extracting a successful value. This is typed return propagation, not interception of a panic or a guarantee that every Result must be handled. | [D137](#source-d137) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | Result is ordinary recoverable failure; panic may unwind or abort according to panic strategy. process::abort immediately terminates without stack destructors or normal buffer flushing, while an aborting panic still runs the panic hook. Neither abort route is catch_unwind recovery. | [D136](#source-d136), [D139](#source-d139), [D140](#source-d140) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | catch_unwind observes an already-unwound failure; corophage demonstrates ordinary single-shot effect resumption, not an inspected handler selecting failure-site retry/use-value restarts. Targeted restart-library searches also surfaced SIM runtime APIs without a retrieved qualifying protocol. A concrete failure-site witness remains unqualified. | [D139](#source-d139), [D141](#source-d141) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | Error::source returns an optional underlying Error; the documented SuperError wrapper exposes its lower-level cause. Implementations must retain/provide this link: a display message alone does not automatically preserve causal structure. | [D138](#source-d138) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | tooling | Verus checks requires/ensures specifications, including trait implementations obeying a trait's preconditions and guarantees. This applies to verified supported code; assume and external-body specifications create trusted obligations rather than proved implementation behavior. | [D86](#source-d86), [D105](#source-d105) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | tooling | Verus loop invariants must hold initially and be preserved; the tutorial's idx<n invariant fails at the final iteration whereas the appropriate boundary allows termination. These are checked annotated-state obligations within the verifier model, not automatic runtime invariants on every Rust value. | [D16](#source-d16), [D105](#source-d105) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | Corophage 0.5.0 indexes Program by declared and remaining effects and exposes execution only after Remaining becomes CNil. This constrains encoded effect operations and handler completeness, not arbitrary I/O inside Rust bodies; the separately read rolling README must not be treated as the same API version. 2026-10-12 recheck: docs.rs now displays corophage 0.6.1 with the same Effs/Remaining carrier, handle/handle_all subset removal and run only at a CNil remainder (returning Result<_, Cancelled>); the earlier 0.5.0/0.6.0 version gap no longer changes this classification. | [D142](#source-d142), [D141](#source-d141), [D186](#source-d186) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | partial | The retrieved corophage 0.5.0 Program API is generic over Effs and Remaining: new carries the supplied effect set, and handle/handle_all preserve Effs while removing handled subsets from Remaining. This is concrete effect-carrier abstraction, not polymorphism over every observable Rust effect. 2026-10-12 recheck: docs.rs now displays corophage 0.6.1 with the same Effs/Remaining carrier, handle/handle_all subset removal and run only at a CNil remainder (returning Result<_, Cancelled>); the earlier 0.5.0/0.6.0 version gap no longer changes this classification. | [D142](#source-d142), [D186](#source-d186) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | third_party | Corophage's rolling README (0.6.0 example) yields typed operations to installed handlers, which explicitly resume with a value or cancel the computation. Its handlers are single-shot, not replayable continuations; ordinary Rust operations outside that protocol remain ordinary effects. | [D141](#source-d141) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | third_party | cap-std 4.0.3 uses a Dir value for relative filesystem operations and a Pool for permitted network addresses. Passing those values controls access through these APIs; AmbientAuthority is an explicit opt-in, and unrelated ambient Rust APIs remain available. | [D144](#source-d144) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | tooling | Verus separates spec, proof and exec modes; spec-mode calls are restricted to spec functions rather than arbitrary executable operations. This enforces a specification subset, not purity of general Rust functions, and trusted external specifications/assumptions can invalidate the model's intended meaning. | [D143](#source-d143), [D105](#source-d105) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | partial | Cocoon's nightly-dependent research implementation uses Secret labels, MoreSecretThan and checked secret_block macros to restrict confidentiality flows. Its supported subset excludes certain macros/destructors and trusts allowlisted calls; this is not a whole-Rust or side-channel noninterference guarantee. | [D145](#source-d145) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | Verus mechanically checks specifications/proofs for its supported Rust model. Trust includes the verifier/toolchain and explicit assume, external_body and external-function specifications; external trait implementations require care. Acceptance is not a proof of arbitrary unsafe/foreign code, termination or deployment behavior. | [D105](#source-d105), [D86](#source-d86) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | language | Within an async context, .await converts to a future and polls it; Pending suspends the enclosing computation and preserves resumable state. This source-level construct, available since edition 2018, does not itself choose an executor or make blocking calls nonblocking. | [D146](#source-d146) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | Future::poll returns Pending or Ready(Output) and registers the current waker for progress. Futures are generally inert without polling; post-completion polling has no useful general contract. This value-level protocol does not itself supply a scheduler, bounded completion or universal cancellation semantics. | [D147](#source-d147) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | Tokio JoinSet groups tasks; the documented join_next loop waits for completion, and shutdown aborts then joins all members. Dropping the set aborts without awaiting completion, so the type alone does not enforce lexical joining on every exit; non-yielding or started blocking work can delay shutdown. | [D151](#source-d151), [D123](#source-d123) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | third_party | Tokio abort schedules shutdown at a yielded await; local destructors run, and awaiting the JoinHandle observes completion. A task may finish normally before observing abort. Already-running spawn_blocking work cannot be aborted, so this is neither immediate preemption nor rollback of external effects. | [D123](#source-d123) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | third_party | Tokio timeout returns Elapsed if its future remains pending past the duration, but the inspected contract polls the future first: non-yielding work can overrun and still succeed. Dropping the timeout cancels that future, not necessarily separately spawned or external work; a configured timer runtime is required. | [D150](#source-d150) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | third_party | Tokio 1.53.2 LocalKey::scope binds a value to a particular future and drops it on completion; with accesses it by shared reference and try_with reports missing context. Explicit scoping avoids a shared global variable, but aliased mutable payloads still need synchronization and access outside scope can panic. | [D148](#source-d148) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | third_party | corosensei 0.3.4 preserves a separate stack and lets a coroutine suspend from nested calls, yielding values and accepting resume input. Supported targets are enumerated. Suspended-stack Drop unwinding requires both the unwind feature and -C panic=unwind; panic propagation completes the coroutine rather than permitting resumption. | [D62](#source-d62), [D63](#source-d63) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | third_party | Tokio's bounded mpsc send waits for receiver capacity; unbounded send does not. Dropping the receiver rejects further sends and drops unread messages; close followed by draining is the documented clean shutdown. The message-count bound is not a bound on payload size or all producers' retained memory. | [D149](#source-d149) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | std 1.99 spawns native OS threads sharing process memory through sound owned/shared data; JoinHandle::join waits and reports a thread panic as a result. Dropping a handle detaches rather than joins, and main-thread termination ends other threads without guaranteeing their destructors run. | [D153](#source-d153) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | std 1.99 mpsc channels send typed values between threads: channel is conceptually unbounded, sync_channel has a fixed buffer and blocks senders when full, and capacity zero is a rendezvous. Disconnection is returned as an error; buffered messages do not provide durable delivery or a byte bound for payloads. | [D154](#source-d154) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | third_party | Ractor 0.16.5 supplies actors with queued messages, typed private State and a handler receiving mutable state; its PingPong example changes a u8 counter. Actor serialization is not a capability boundary: state can contain shared handles, and kill signals can interrupt work. Actor lifecycle and supervision are provider contracts, not a Rust actor primitive. | [D157](#source-d157) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | language | Send controls safe ownership transfer and Sync controls shared-reference transfer across threads; UnsafeCell and Rc examples show why unrestricted shared mutation is rejected. Exclusive borrows and sound synchronization wrappers constrain concurrent access, but unsafe implementations can violate their obligations and these types do not remove ambient filesystem or process authority. | [D152](#source-d152) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | std Mutex provides guard-based mutual exclusion; dropping the guard unlocks. Poisoning after panic is advisory, may be skipped in documented situations and can be explicitly recovered, so it is not an unsafe-code soundness barrier. Condvar waits atomically release and reacquire the lock, can wake spuriously and require rechecking the predicate. | [D155](#source-d155), [D156](#source-d156) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | language | Safe Rust combines exclusive mutable access with Send and Sync bounds to exclude data races in its sound safe subset. These unsafe traits may be implemented by library authors, so the guarantee depends on sound unsafe code and FFI; it does not exclude deadlock, atomic logical races or incorrect protocols. | [D152](#source-d152) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | third_party | stm 0.4 composes TVar reads and writes inside atomically; a transaction validates and commits its logged changes together or retries. retry and alternatives permit blocking/composition, and panic abandons the transaction. Arbitrary I/O or mutation outside TVars is not rolled back; nested atomically is rejected and starvation is not ruled out. | [D160](#source-d160) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | third_party | Rayon 1.12 parallel iterators provide par_iter/par_iter_mut with map, reductions and for_each; the documented operations divide collection work among workers. The API and trait bounds qualify concurrency, not a universal speedup, stable execution order or constant allocation cost. | [D159](#source-d159) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | third_party | Restate Rust SDK 0.12.1 service/object/workflow clients route calls through a durable runtime and return results or handler errors. Retryable handler failures are retried by default, while TerminalError ends that retry path; a configured side-effect retry policy can bound attempts or duration. This requires the Restate service infrastructure and is not guaranteed network progress or rollback of arbitrary external actions. | [D161](#source-d161), [D162](#source-d162), [D163](#source-d163) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | third_party | ractor-supervisor 0.2 creates static OneForOne, OneForAll or RestForOne relationships and dynamic OneForOne supervision; child restart policy and supervisor failure determine propagation. Children must be started through the provider's required named supervision path, not an arbitrary linked spawn. Base Ractor pre_start panics return spawn failures before linkage rather than linked supervision events; ractor-supervisor handles such spawn errors through its restart strategy. panic=abort remains outside recoverable supervision. | [D158](#source-d158), [D157](#source-d157) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | third_party | ractor-supervisor 0.2 defines permanent/transient/temporary child policies, restart strategies, backoff and a max_restarts/max_window intensity limit whose breach causes abnormal supervisor shutdown. Ractor distinguishes graceful stop from interrupting kill; pre-start failure and panic=abort are outside ordinary linked panic recovery. No bounded graceful shutdown for arbitrary noncooperating work is established. | [D158](#source-d158), [D157](#source-d157) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | third_party | Restate SDK 0.12.1 exposes workflows, durable state and journaled context operations backed by the Restate runtime; invocation progress can be recovered after worker failure instead of relying on a Rust stack surviving. Retryable errors may retry indefinitely by default. Durability is scoped to runtime-recorded operations and storage configuration, not arbitrary process memory or all external side effects. | [D161](#source-d161), [D162](#source-d162) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | third_party | Restate journals context operations and side-effect results so retries replay recorded outcomes; ContextSideEffects::run must be awaited as documented and may not nest context actions. Deployment endpoints are pinned for in-flight invocations; changing journaled operation order is not automatically compatible. Unrecorded nondeterminism and an external effect repeated before its result is journaled remain explicit hazards. | [D162](#source-d162), [D164](#source-d164) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | third_party | Restate accepts explicit idempotency keys on requests and deduplicates matching invocation identities, retaining the response for the configured retention window (the HTTP guide's default is 24 hours). Internal-call keys added by newer runtimes identify their originating invocation; they do not merge different incoming operations. Expiry or a different key permits another execution, and arbitrary external effects still need their own identity contract. | [D163](#source-d163), [D165](#source-d165) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | partial | hot-lib-reloader documents a concrete stable host State carrying serde_json::Value while reloaded code decodes an InnerState and writes it back, with before/after reload notifications for serialization. This permits application-defined schema conversion at a controlled boundary. Changed exported signatures/layouts, arbitrary live frames and unsynchronized outstanding values are not transparently migrated; Rust ABI stability is not supplied by the loader. | [D90](#source-d90) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | Investigated Stateright's always/eventually model-checking properties and kube's concrete reconciliation loop, plus a targeted upstream stabilization search. Neither inspected route establishes both closure and convergence from a stated corrupted-state set with fairness assumptions for a Rust protocol. No stabilization credit is assigned; reopen with a pinned protocol model and its fault-state invariant/convergence proof, not merely successful retry. | [D168](#source-d168), [D166](#source-d166) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | third_party | kube's Controller runs a continuously polled reconciliation loop with watch/ownership triggers and error requeue policy. Its ConfigMap-generator example reads desired content from the custom resource and applies an owned ConfigMap, with a 300-second reschedule. This is a concrete authoritative-spec-to-derived-object repair pattern; idempotency, deletion policy and successful API access remain application obligations. | [D166](#source-d166), [D167](#source-d167) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | Specified constant contexts must evaluate supported expressions at compile time, including permitted const fn calls; other contexts need not do so. The Reference restricts operands and operations, including Drop-related cases and non-async const functions, and overflow or out-of-bounds evaluation is an error in required const contexts. This is not arbitrary compile-time host execution. | [D44](#source-d44) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | language | macro_rules matches token trees/syntax fragments and substitutes a transcriber before ordinary checking. This is token-level preprocessing with Rust fragment and repetition rules, not an unrestricted C-style raw-line preprocessor; expansion still must parse and type-check in its destination. | [D172](#source-d172) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | partial | macro_rules uses mixed-site hygiene: local variables and loop/block labels resolve at the definition site, while other symbols resolve at the invocation site; separate invocations do not share such locals. $crate addresses the defining crate but does not bypass visibility. Procedural macros are explicitly unhygienic, so Rust does not give one uniform capture-avoidance rule to every macro facility. | [D172](#source-d172), [S13](../profiles/rust.md#source-s13) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | language | Procedural macros execute Rust code during compilation over TokenStreams and can generate items or transform annotated syntax; derives are one form. Their crate/use restrictions and compiler checking are specified, but generated tokens are unhygienic, a panic becomes a compilation error, and an endless macro loop can hang the compiler. | [S13](../profiles/rust.md#source-s13) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | Custom derive procedural macros receive the token stream of a struct, enum or union and emit additional items, with declared helper attributes available to the derive. Generated implementations are checked as Rust; successful generation does not establish the semantic laws of a trait. A separate proc-macro crate and ordinary compiler authority are part of the mechanism. | [S13](../profiles/rust.md#source-s13) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | partial | Gluon's embedded-language compiler pipeline exposes a Typecheckable stage that yields checked TypecheckValue before later compilation/execution. This is a concrete checked multi-stage DSL API hosted in Rust, not typed quotation of arbitrary Rust syntax or proof that generated native code preserves Rust source semantics. The rendered API inspected is 0.18.2, despite a newer version in the search index. | [D174](#source-d174) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | partial | Rust's recursion_limit enforces a compiler recursion-depth budget (default 128) for operations such as macro expansion. type_length_limit enforcement additionally requires the documented nightly -Z flag; its attribute alone is not a portable enforced budget. These are not CPU, memory or wall-time fuel for arbitrary procedural macros, which can still loop indefinitely. | [D171](#source-d171), [S13](../profiles/rust.md#source-s13) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | tooling | Rust procedural macros normally inherit compiler authority, but Cackle provides an opt-in Linux bubblewrap sandbox for build scripts and rustc. Configuration can deny network access and restrict writable paths/environment; permissions can also be loosened or sandboxing disabled. Proc-macro permissions apply to the rustc process collectively, not a separate per-macro security principal, and this is not Rust's default build behavior. | [D169](#source-d169), [D170](#source-d170), [S13](../profiles/rust.md#source-s13) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | language | cfg and cfg_attr select forms and attributes using configuration predicates before normal compilation; target and user-supplied configuration are explicit inputs. Cargo feature names are a convention of that build system, not automatic dependency isolation. A cfg! boolean expression does not itself remove otherwise type-checked code. 2026-10-12 recheck: Rust 1.95.0 adds cfg_select!, which expands to the first arm whose configuration predicate holds. | [D173](#source-d173), [D185](#source-d185) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | standard_library | std::any::Any exposes the runtime TypeId of an underlying 'static value and checked downcasts through trait objects. This is useful runtime type inspection, not builtin enumeration of arbitrary fields or method bodies; borrowed non-'static payloads are outside Any's bound. Field-oriented reflection requires an additional opted-in provider. | [D82](#source-d82) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | Rust attributes attach structured metadata to items and other permitted forms, including builtin, tool, derive-helper and procedural attribute uses. Inner/outer placement and meta-item syntax are specified; tool consumption and unsafe-attribute obligations are distinct from runtime retention, which is not automatic. | [D175](#source-d175) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | third_party | Rhai 1.26.1 Engine compiles/interprets runtime-provided scripts and returns evaluation errors; registered native functions, scope values and module resolver determine reachable host authority. Operation limits are configurable but default to unlimited, count a native call as one operation and can be disabled by unchecked mode. This is an embedded DSL, not an OS sandbox or a wall-time bound on host callbacks. | [D176](#source-d176), [D177](#source-d177), [D178](#source-d178) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | third_party | Bevy Reflect 0.19.1 derives structural reflection and supplies name-based field access plus DynamicStruct::insert for runtime-selected member sets. Such a dynamic value may represent a concrete type without actually being that type; treating it as the represented concrete instance can fail. Reflection requires the documented trait/field bounds and does not mutate an existing Rust struct's layout. | [D179](#source-d179) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | third_party | Serde derive attributes describe field naming, omission/default and unknown-field behavior; Schemars 1.2.2 derives JsonSchema and schema_for! produces an explicit JSON schema aligned with supported Serde attributes. Value-derived schemas can be less precise than type-derived schemas, and the default schema dialect is not a permanent version promise. This describes serialized shape, not native memory layout. | [D180](#source-d180), [D181](#source-d181) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | third_party | backtrace 0.3 exposes frame tracing and symbol resolution for a running program. Frames/names/locations are best-effort and depend on target, unwind tables, debug information and optimization; unsupported targets and missing metadata can yield little information, and corrupt unwind data may cause a native fault. This does not recover all optimized-away frames or live local variables. | [D182](#source-d182) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | partial | todo! can occupy an expression in an otherwise typed function and lets other completed paths compile and execute, as the standard macro's example demonstrates. Reaching the placeholder always panics; it does not resume with a typed hole value or provide a proof-assistant-style list of local goals. It is a typed-context placeholder with deliberately failing execution. | [D183](#source-d183) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | std supplies filesystem, process, socket and wall/monotonic time APIs; host capabilities vary. | [S4](../profiles/rust.md#source-s4) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | std supplies filesystem, process, socket and wall/monotonic time APIs; host capabilities vary. | [S4](../profiles/rust.md#source-s4) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | std supplies filesystem, process, socket and wall/monotonic time APIs; host capabilities vary. | [S4](../profiles/rust.md#source-s4) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.database](../detail-features/f30.md#f30database) Database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | std supplies filesystem, process, socket and wall/monotonic time APIs; host capabilities vary. | [S4](../profiles/rust.md#source-s4) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Cargo manages packages and workspaces; this is not a dependency safety proof. | [S11](../profiles/rust.md#source-s11) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | Cargo manages packages and workspaces; this is not a dependency safety proof. | [S11](../profiles/rust.md#source-s11) |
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
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | rustc red-green query invalidation reuses unchanged results; this is not an agent recovery guarantee. | [S7](../profiles/rust.md#source-s7) |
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
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | language | Unsafe foreign interfaces require layout, callback-lifetime and unwind compatibility; C ABI exports are explicit. | [S5](../profiles/rust.md#source-s5) |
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

## Source D7

[Rust slice sorting, selection, searching and indexing](https://doc.rust-lang.org/std/primitive.slice.html)

Inspected: std 1.99.0 (b940084d7 2026-09-28): sort/by/key/cached_key, unstable variants, binary_search, partition_point, select_nth_unstable, get/get_unchecked; current implementation and panic sections.

Limits: Stable runtime APIs only; const stability is separate. partial_sort_unstable and sort_floats are nightly. No execution or measured complexity.

## Source D4

[Rust Reference: functions](https://doc.rust-lang.org/reference/items/functions.html)

Inspected: Named function calls, parameters, return types, tail expressions and explicit return.

Limits: Targeted documentary review; no new execution.

## Source D5

[Rust Reference: if expressions](https://doc.rust-lang.org/reference/expressions/if-expr.html)

Inspected: Boolean and pattern branches, else and expression results.

Limits: Targeted documentary review; no new execution.

## Source D6

[Rust by Example: linked-list testcase](https://doc.rust-lang.org/rust-by-example/custom_types/enum/testcase_linked_list.html)

Inspected: Cons/Nil single-link construction with Box and explicitly recursive len/stringify.

Limits: Targeted documentary review; no new execution.

## Source D1

[std::collections::LinkedList](https://doc.rust-lang.org/std/collections/struct.LinkedList.html)

Inspected: Doubly linked nodes, end operations, append, iterators; nightly APIs distinguished.

Limits: Targeted documentary review; no new execution.

## Source D2

[Statements and let bindings](https://doc.rust-lang.org/reference/statements.html)

Inspected: Local bindings, mutability, patterns and initializer rules.

Limits: Targeted documentary review; no new execution.

## Source D3

[Standard collections](https://doc.rust-lang.org/std/collections/index.html)

Inspected: Vector, deque, hashing, ordered trees, heap and iterator contracts.

Limits: Targeted documentary review; no new execution.

## Source D8

[Rust Reference: variables](https://doc.rust-lang.org/reference/variables.html)

Inspected: Local/parameter mutability; initialization through every reachable path.

Limits: Safe initialized bindings; not an audit of unsafe uninitialized storage.

## Source D9

[Rust Reference: scopes](https://doc.rust-lang.org/reference/names/scopes.html)

Inspected: Pattern binding scope, item boundaries and shadowing exceptions.

Limits: Lexical-name rules, not an exhaustive dynamic-context library review.

## Source D10

[Rust Reference: constants](https://doc.rust-lang.org/reference/items/constant-items.html)

Inspected: Typed constant items, evaluation and inlining rather than storage identity.

Limits: Constants are not immutable runtime let bindings.

## Source D11

[Rust Reference: operators](https://doc.rust-lang.org/reference/expressions/operator-expr.html)

Inspected: Borrow lifetime, lazy booleans, assignment result/order and primitive versus trait compound assignment.

Limits: Current Reference rules; no execution or optimizer qualification.

## Source D12

[Rust Reference: expressions](https://doc.rust-lang.org/reference/expressions.html)

Inspected: Expression grammar and left-to-right operand/call evaluation list.

Limits: Assignment and conditional operands use their own rules.

## Source D13

[Rust by Example: loop](https://doc.rust-lang.org/rust-by-example/flow_control/loop.html)

Inspected: Body increment/output followed by conditional break, with continue example.

Limits: Documented postcondition construction, not do-while syntax; continue skips later tests.

## Source D14

[Rust Unstable Book: explicit tail calls](https://doc.rust-lang.org/unstable-book/language-features/explicit-tail-calls.html)

Inspected: become expression and explicit_tail_calls feature gate.

Limits: Unstable experiment, not a stable Rust guarantee.

## Source D15

[rustc explicit-tail-call tracking issue](https://github.com/rust-lang/rust/issues/112788)

Inspected: Current experimental status, implementation history and unresolved target/ABI/by-value concerns.

Limits: RFC 3407 is not accepted according to this issue; not execution or stabilization evidence.

## Source D16

[Verus: loops and invariants](https://verus-lang.github.io/verus/guide/while.html)

Inspected: Rolling guide loop_triangle: invariant, decreases and modular loop isolation.

Limits: Separate Verus verification tool and annotated subset; release/toolchain not pinned or executed.

## Source D17

[Rust Reference: structs](https://doc.rust-lang.org/reference/items/structs.html)

Inspected: Named-field nominal products, tuple structs and unspecified default layout.

Limits: Product semantics do not establish a C ABI layout.

## Source D18

[Rust Reference: enumerations](https://doc.rust-lang.org/reference/items/enumerations.html)

Inspected: Unit, tuple and struct variants; discriminants.

Limits: Ordinary enums, not an FFI encoding guarantee.

## Source D19

[Rust Reference: tuples](https://doc.rust-lang.org/reference/types/tuple.html)

Inspected: Heterogeneous positional types, numeric fields and unit.

Limits: Not nominal tuple structs.

## Source D20

[Rust Reference: match expressions](https://doc.rust-lang.org/reference/expressions/match-expr.html)

Inspected: Scrutinee matching, arm binding compatibility and guard evaluation/move timing.

Limits: Computed scrutinees and guards do not by themselves qualify reusable active patterns.

## Source D21

[Rust compiler guide: exhaustiveness](https://rustc-dev-guide.rust-lang.org/pat-exhaustive-checking.html)

Inspected: Usefulness, irrefutability, non-exhaustive diagnostics, check_match/rustc_pattern_analysis and empty-type caveats.

Limits: Implementation description, not proof of the checker or all unsafe empty-place cases.

## Source D22

[Rust Reference: struct expressions](https://doc.rust-lang.org/reference/expressions/struct-expr.html)

Inspected: Functional update syntax, same-type base, field visibility, move/copy of omitted fields.

Limits: No promise of a deep copy or continued usability of moved fields.

## Source D23

[Rust Reference: arrays and indexing](https://doc.rust-lang.org/reference/expressions/array-expr.html)

Inspected: Repeat evaluation, const exceptions, nested two-dimensional examples and checked indexing.

Limits: Nested fixed arrays, not a runtime-rank tensor API.

## Source D24

[Rust Reference: array types](https://doc.rust-lang.org/reference/types/array.html)

Inspected: Extent in [T; N], constant usize length, initialized elements and safe access.

Limits: Placement is separate from fixed extent.

## Source D25

[Rust Reference: slice types](https://doc.rust-lang.org/reference/types/slice.html)

Inspected: Unsized [T], shared/mutable borrowed views and owned Box<[T]>.

Limits: A slice type is not inherently borrowed; pointer form matters.

## Source D26

[Rust std: Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html)

Inspected: 1.99.0 capacity/reallocation, guarantees, raw-pointer validity, dedup/by/by_key and insertion shifts.

Limits: No fixed growth factor; safe borrows and raw-pointer obligations differ.

## Source D27

[Rust std: Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)

Inspected: 1.99.0 find/position, partition and nightly partition_in_place; cloned.

Limits: Iterator consumption is not mutation of a borrowed input; arbitrary Extend targets need their own order contract.

## Source D28

[ndarray crate documentation](https://docs.rs/ndarray/latest/ndarray/)

Inspected: Displayed 0.17.2: dimensionality, shape/strides, owned arrays/views, indexing and feature flags.

Limits: External rust-ndarray provider; optional BLAS needs configuration; no install, audit or performance qualification.

## Source D29

[intrusive-collections crate documentation](https://docs.rs/intrusive-collections/latest/intrusive_collections/)

Inspected: Displayed 0.10.3: links/adapters, cursors, scoped borrowed collections and lifetime obligations.

Limits: External intrusive-collections project; custom unsafe adapters remain a trust boundary; no install or audit.

## Source D30

[im immutable collections](https://docs.rs/im/latest/im/)

Inspected: Displayed 15.1.0: persistent structures, structural sharing and copy-on-write.

Limits: External im project; documentation speed comparisons were not adopted as measurements.

## Source D31

[im persistent Vector](https://docs.rs/im/latest/im/struct.Vector.html)

Inspected: 15.1.0 Vector RRB representation, update(&self) and copy-on-write operations.

Limits: Clone bounds and retained versions matter; deep immutability of element referents is not promised.

## Source D32

[itertools sorted iterator APIs](https://docs.rs/itertools/latest/itertools/trait.Itertools.html)

Inspected: Displayed 0.15.0: sorted/by and borrowed-versus-consuming iteration contract.

Limits: External rust-itertools provider; eager allocation, not streaming or deep-copy semantics.

## Source D33

[Rust std: LocalKey](https://doc.rust-lang.org/std/thread/struct.LocalKey.html)

Inspected: 1.99.0 explicit TLS key, with closure, Cell access and platform cleanup caveats.

Limits: Thread-local storage is not caller-environment name resolution.

## Source D34

[Rust core Iterator partition implementation](https://doc.rust-lang.org/src/core/iter/traits/iterator.rs.html)

Inspected: 1.99.0 iterator.rs source lines 2267-2294: fold and Extend::extend_one dispatch.

Limits: Current default implementation with Vec targets; generic Extend has no universal sequence-order contract.

## Source D35

[Rust Reference: ranges](https://doc.rust-lang.org/reference/expressions/range-expr.html)

Inspected: Half-open/inclusive endpoints and for-range example.

Limits: Only iteratable ranges qualify for for; range syntax alone does not make every type iterable.

## Source D36

[Rust std: HashSet](https://doc.rust-lang.org/std/collections/struct.HashSet.html)

Inspected: 1.99.0 HashMap-backed set, Eq/Hash consistency, mutation logic errors and seeded hashing.

Limits: Custom hashers can weaken HashDoS protection; not a security audit.

## Source D37

[Rust std: BTreeSet](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html)

Inspected: 1.99.0 Ord-based key contract, sorted iteration and key mutation logic errors.

Limits: Logical ordering errors are distinct from memory-unsafe behavior.

## Source D38

[Rust str UTF-8 and string operations](https://doc.rust-lang.org/std/primitive.str.html)

Inspected: std 1.99.0: UTF-8 invariant, from_utf8, chars/char_indices, get/range indexing, find and split; D7 slice join was also re-inspected.

Limits: Documentary contract review only; no execution, benchmark, numerical-accuracy measurement or deployment qualification.

## Source D39

[Rust formatting](https://doc.rust-lang.org/std/fmt/index.html)

Inspected: std 1.99.0: format!, named arguments, width/precision, traits and localization.

Limits: Literal format checking is compile-time; argument evaluation and formatter/writer callbacks execute at runtime. No callback-cost or allocation bound.

## Source D40

[Rust numeric types](https://doc.rust-lang.org/reference/types/numeric.html)

Inspected: Rolling Reference inspected 2026-10-03: integer widths, pointer-sized integers, f32/f64.

Limits: Documentary contract review only; no execution, benchmark, numerical-accuracy measurement or deployment qualification.

## Source D41

[Rust i32 numeric and byte APIs](https://doc.rust-lang.org/std/primitive.i32.html)

Inspected: std 1.99.0: checked/wrapping/saturating arithmetic, strict_add, checked_shl, endian byte conversions and from_str_radix.

Limits: i32 exemplars do not imply identical const stabilization across all methods/types; invalid count checks are not checks for shifted-out bits.

## Source D42

[Rust binary32 semantics](https://doc.rust-lang.org/std/primitive.f32.html)

Inspected: std 1.99.0: IEEE-754 binary32, arithmetic rounding and NaN bit-pattern nondeterminism.

Limits: No portable NaN payload/sign identity or bitwise equivalence across all compiler modes inferred.

## Source D43

[Rust binary64 mathematical APIs](https://doc.rust-lang.org/std/primitive.f64.html)

Inspected: std 1.99.0: sqrt, logarithms/trigonometry/powers, round and round_ties_even precision and special cases.

Limits: Correct rounding for sqrt is not a guarantee for transcendental functions or arbitrary decimal-text round trips.

## Source D44

[Rust constant evaluation](https://doc.rust-lang.org/reference/const_eval.html)

Inspected: Rolling Reference: constant contexts reject overflow and out-of-bounds evaluation.

Limits: Runtime checks and compile-time errors are distinct; D11 overflow/operator sections freshly re-inspected for compiler flags.

## Source D45

[Rust portable SIMD](https://doc.rust-lang.org/std/simd/index.html)

Inspected: std 1.99.0 page: portable_simd nightly feature #86656, Simd<T,N>, target-specific arch alternative and portability caveats.

Limits: Nightly experiment is not stable Rust; vector API does not guarantee hardware instruction selection or speedup.

## Source D46

[unicode-segmentation API](https://docs.rs/unicode-segmentation/latest/unicode_segmentation/)

Inspected: Displayed unicode-segmentation 1.13.3: UnicodeSegmentation::graphemes(true), borrowed extended grapheme clusters under UAX #29.

Limits: External crate; user-perceived characters are the documented segmentation model, not universal linguistic agreement.

## Source D47

[unicode-segmentation Unicode tables](https://docs.rs/unicode-segmentation/latest/src/unicode_segmentation/tables.rs.html)

Inspected: Displayed 1.13.3 source: UNICODE_VERSION = (17, 0, 0).

Limits: Versioned observation of generated data, not a fresh conformance test.

## Source D48

[unicode-normalization normalization forms](https://docs.rs/unicode-normalization/latest/unicode_normalization/trait.UnicodeNormalization.html)

Inspected: Displayed unicode-normalization 0.1.25: nfd/nfkd/nfc/nfkc iterators and optional stream_safe transformation.

Limits: External Unicode-rs provider; stream-safe insertion is an additional transformation, not a UTF-8 storage invariant.

## Source D49

[Rust regex engine](https://docs.rs/regex/latest/regex/)

Inspected: Displayed regex 1.13.1: syntax restrictions, untrusted-pattern/input guidance, O(m*n) single-search and quadratic all-match iteration limits.

Limits: m denotes compiled expression size and n input length; documentary bounds are not measured timings or an application budget.

## Source D50

[encoding_rs transcoding contracts](https://docs.rs/encoding_rs/latest/encoding_rs/struct.Encoding.html)

Inspected: Displayed encoding_rs 0.8.42: named WHATWG encodings, decode/BOM/error policy, no-replacement decode, encode unmappable policy and streaming constructors.

Limits: External encoding_rs provider; replacement/numeric-reference output is not lossless transcoding; whole-buffer calls cannot substitute blindly for streaming state.

## Source D51

[base64 engines](https://docs.rs/base64/latest/base64/)

Inspected: Displayed base64 0.23.1: STANDARD/NO_PAD, configured alphabets/padding, decode errors and allocating/caller-buffer APIs.

Limits: External crate; selected engine configuration is part of the wire-format contract.

## Source D52

[ICU4X collation](https://docs.rs/icu_collator/latest/icu_collator/)

Inspected: Displayed icu_collator 2.3.1: Collator::try_new locale preferences, strength and compare.

Limits: External ICU4X provider; selected locale/options and data provider must be fixed for reproducible ordering.

## Source D53

[ICU4X compiled collation data](https://docs.rs/icu_collator_data/latest/icu_collator_data/)

Inspected: Displayed icu_collator_data 2.3.0: CLDR 48.2.1, ICU release-78.1-rc, LSTM v0.1.0 input data.

Limits: Latest-page observation, not a dependency-lock audit. Search snippets showed older versions; page body governs this observation.

## Source D54

[num-bigint integers](https://docs.rs/num-bigint/latest/num_bigint/)

Inspected: Displayed num-bigint 0.5.1: BigInt/BigUint, sign/digit storage, arithmetic and heap allocation even without std.

Limits: External num-rs provider; unbounded mathematical width remains limited by memory/time; no constant-time guarantee inferred.

## Source D55

[num-rational rational arithmetic](https://docs.rs/num-rational/latest/num_rational/)

Inspected: Displayed num-rational 0.4.2: Ratio and BigRational alias with num-bigint support.

Limits: BigRational requires its appropriate dependency/feature; this does not assert it uses the independently reviewed num-bigint 0.5.1.

## Source D56

[num-rational construction and failure](https://docs.rs/num-rational/latest/num_rational/struct.Ratio.html)

Inspected: Displayed 0.4.2: new, new_raw, reduced, reciprocal and denominator-zero/zero-reciprocal panic sections.

Limits: Exact rational value is not preservation of an unreduced input pair; fixed-width Ratio<T> does not acquire arbitrary precision.

## Source D57

[num-complex arithmetic](https://docs.rs/num-complex/0.4.6/num_complex/struct.Complex.html)

Inspected: num-complex 0.4.6: Cartesian re/im components, arithmetic and norm_sqr.

Limits: External num-rs provider; component type determines overflow/rounding and resource behavior.

## Source D58

[rust_decimal arithmetic](https://docs.rs/rust_decimal/1.43.0/rust_decimal/struct.Decimal.html)

Inspected: rust_decimal 1.43.0: 96-bit coefficient, MAX_SCALE/constructors, checked operations, round_dp and rescale rounding policies.

Limits: Finite scale/precision; ties-even round_dp must not be confused with rescale's midpoint-away-from-zero policy.

## Source D59

[statrs descriptive statistics](https://docs.rs/statrs/latest/statrs/statistics/trait.Statistics.html)

Inspected: Displayed statrs 0.19.1: mean, variance and population_variance, NaN and empty/short-input contracts.

Limits: External statrs provider. f64 calculations and example tolerances are not universal forward-error bounds; no algorithm benchmark or independent numerical audit.

## Source D60

[FnOnce consuming call interface](https://doc.rust-lang.org/std/ops/trait.FnOnce.html)

Inspected: std 1.99.0: by-value call operator, Fn/FnMut subtraits, consume_with_relish moved-capture example and nightly-only call_once tuple API.

Limits: Calling syntax and inferred FnOnce are stable; direct call_once remains marked fn_traits experimental. A consuming value is not an exactly-once effect guarantee.

## Source D61

[Partial application macro](https://docs.rs/partial_application/latest/partial_application/macro.partial.html)

Inspected: Displayed partial_application 0.2.1: partial! syntax, underscore forwarding, expression insertion and move closure expansion.

Limits: External macro; bound expressions can run at invocation, not necessarily at wrapper creation. No execution or compatibility audit.

## Source D62

[Stackful coroutine construction and features](https://docs.rs/corosensei/latest/corosensei/)

Inspected: Displayed corosensei 0.3.4: new/resume/suspend example, supported targets, panic propagation, linked backtraces, stack cleanup and default-stack/unwind feature boundaries.

Limits: Separate stack and provider-specific assembly/OS support. Default unwind cleanup is conditional; no multishot continuation or cross-thread safety claim.

## Source D63

[Coroutine resumption and drop contracts](https://docs.rs/corosensei/latest/corosensei/struct.Coroutine.html)

Inspected: corosensei 0.3.4: new/with_stack 'static bounds; unchecked borrow obligations; resume, done, panic-after-completion, Drop/force_unwind and non-Send rationale.

Limits: Single live coroutine state; safe constructors do not capture arbitrary caller continuations. Forced-unwind failure aborts; unsafe lifetime/send extensions remain caller obligations.

## Source D64

[Async stream generator macros](https://docs.rs/async-stream/latest/async_stream/)

Inspected: async-stream 0.3.6: stream!/try_stream!, pinning and next().await examples, await in accept loop, yield-to-send.await implementation.

Limits: Third-party procedural macros usable without unstable features; Stream is supplied by the futures ecosystem, not a guaranteed async cleanup protocol.

## Source D65

[Asynchronous next-step stream protocol](https://docs.rs/futures-core/latest/futures_core/stream/trait.Stream.html)

Inspected: Displayed futures-core 0.3.34: Pin/Context poll_next, Pending notification, Ready(Some)/Ready(None), post-exhaustion restrictions and fuse alternative.

Limits: No universal cancellation/close method or allocation bound; polling after None may panic or block but must remain memory-safe.

## Source D66

[Comprehension macro documented construction](https://docs.rs/comprende/latest/comprende/)

Inspected: Indexed primary API text identified comprende 1.0.0 and its c! vector/map/statement examples, nested for/if clauses and left-to-right expansion.

Limits: Full page and pinned source fetches failed; capability is bounded to the retrieved primary API examples, not source expansion/compatibility/performance verification.

## Source D67

[Map adapter implementation](https://doc.rust-lang.org/src/core/iter/adapters/map.rs.html)

Inspected: Current std 1.99.0 source: Map fields/new, lazy next, forward/reverse side-effect examples, map_fold/map_try_fold and delegation to source fold/try_fold.

Limits: Inspected implementation, not a universal optimizer or allocation guarantee. Callback/source/terminal collection may allocate.

## Source D68

[Filter adapter implementation](https://doc.rust-lang.org/src/core/iter/adapters/filter.rs.html)

Inspected: Current std 1.99.0 source: Filter fields/new, next via find, filter_fold/filter_try_fold and delegated fold/try_fold; DoubleEndedIterator scope.

Limits: No intermediate result collection in the selected adapter paths; internal specialized methods and generated machine code were not audited.

## Source D69

[Bon named function builder](https://bon-rs.com/guide/overview)

Inspected: Rolling Bon v3 guide: #[builder] function example, named setters, optional arguments, call() finisher and compile-time-checked builder description.

Limits: Generated method-chain API, not Rust native keyword arguments; unpinned v3 guide and no macro execution.

## Source D70

[Bon defaults and evaluation context](https://bon-rs.com/reference/builder/member/default)

Inspected: Rolling Bon v3: default/default=expression, lazy evaluation inside finishing method, maybe_ setter None behavior, declaration-order references to earlier members; tuple-returning function example.

Limits: Default expressions retain ordinary user-code effects/failures. This is generated builder behavior, not definition-time evaluation or a core parameter rule.

## Source D71

[Bon positional versus named members](https://bon-rs.com/guide/basics/positional-members)

Inspected: Rolling Bon v3: ordinary named builder members contrasted with start_fn and finish_fn positional members; function and method examples.

Limits: Named-only interface is relative to generated builder API; original/raw escape hatches or custom visibility configurations are not a native keyword-only guarantee.

## Source D72

[Rust external variadic calls](https://doc.rust-lang.org/reference/items/external-blocks.html)

Inspected: Rolling Reference inspected 2026-10-03: items.extern.variadic and .conventions, final variadic tail, supported ABI strings and unsafe argument-type/count warning.

Limits: Claim concerns documented extern variadic call boundary, not stable general Rust variadic definitions or every target's ABI. Rolling Functions and Unstable Book definition examples differ in explicit feature gating.

## Source D73

[Iterator optimization rationale](https://doc.rust-lang.org/book/ch13-04-performance.html)

Inspected: Current Book: loop versus iterator search example, bounded historical benchmark, optimization toward the same assembly in many cases.

Limits: Not a fresh measurement or all-target optimizer contract; paired with inspected Map/Filter fold implementations rather than extrapolating benchmark numbers.

## Source D74

[Rust object-oriented facilities and inheritance boundary](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html)

Inspected: Rolling Book inspected 2026-10-03: Objects Contain Data and Behavior; Encapsulation with private-field AveragedCollection; Inheritance as a Type System and as Code Sharing.

Limits: Struct/impl and default-trait constructions, not a native class construct, class storage inheritance or performance measurement.

## Source D75

[Implementation blocks and coherence](https://doc.rust-lang.org/reference/items/implementations.html)

Inspected: Rolling stable Reference: inherent implementations, trait implementations, overlapping implementations and orphan-rule conditions including uncovered parameters and fundamental types.

Limits: Selected source-level rules; no nightly specialization, machine-level dictionary or ABI qualification.

## Source D76

[Field expressions and automatic dereferencing](https://doc.rust-lang.org/reference/expressions/field-expr.html)

Inspected: expr.field intro/struct-tuple selection, automatic dereferencing via Deref/DerefMut, borrowing and move-out restrictions.

Limits: Establishes a limited field-access hook, not general per-property getters/setters.

## Source D77

[Method-call resolution](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)

Inspected: Receiver candidate construction, autoderef/autoref, inherent/visible trait search order, ambiguity and qualified calls; &self trait versus &mut self inherent example.

Limits: Source-level lookup, not general overload sets or runtime multimethod selection.

## Source D78

[Operator traits](https://doc.rust-lang.org/std/ops/index.html)

Inspected: std 1.99.0 page: overloadable trait-associated operators, Point Add example, excluded assignment/short-circuit operators and value/reference operand consequences.

Limits: Targeted API documentation; no new operators or algebraic-law proof inferred.

## Source D79

[IndexMut place-based indexing](https://doc.rust-lang.org/std/ops/trait.IndexMut.html)

Inspected: std 1.99.0 IndexMut: indexing desugaring, BalanceSide/Balance Index and IndexMut example, required index_mut and panics.

Limits: Returned references define places; not arbitrary setters, bounded-time dispatch or a freshly executed example.

## Source D80

[Pointer equality and identity limits](https://doc.rust-lang.org/std/ptr/fn.eq.html)

Inspected: std 1.99.0 ptr::eq: address versus referent equality, wide-pointer metadata and trait-object vtable duplication/deduplication warning.

Limits: Address identity only; no stable identity across relocation.

## Source D81

[Copy, moves and Clone distinction](https://doc.rust-lang.org/std/marker/trait.Copy.html)

Inspected: std 1.99.0 Copy examples, moves versus bitwise copies, explicit Clone and eligibility/reference/resource restrictions.

Limits: Copying references does not copy their referents; no universal deep-copy guarantee.

## Source D82

[Checked Any downcasts](https://doc.rust-lang.org/std/any/trait.Any.html)

Inspected: std 1.99.0 Any: 'static bound, is, downcast_ref/downcast_mut Option results, separate unchecked/nightly methods.

Limits: Concrete-type recovery, not unrestricted trait-to-trait conversion or non-'static type erasure.

## Source D83

[Explicit construction](https://doc.rust-lang.org/nomicon/constructors.html)

Inspected: Nomicon Constructors: initializing all fields, ordinary new-associated-function convention, no copy/move/assignment constructors.

Limits: Only these construction statements used; other dated advice on the rolling page is not a current allocation/default-trait survey.

## Source D84

[Sealing and representation-hiding forwarding](https://rust-lang.github.io/api-guidelines/future-proofing.html)

Inspected: API Guidelines: C-SEALED private::Sealed supertrait construction; C-NEWTYPE-HIDE MyTransformResult private field and Iterator::next forwarding.

Limits: Concrete manual constructions; sealing limits downstream extension, not future additions by the owner or exhaustive matching of trait objects.

## Source D85

[double-dyn multiple-argument dispatch](https://docs.rs/double-dyn/latest/double_dyn/)

Inspected: Primary indexed docs display double-dyn 0.1.1: macro-generated pair traits/implementations, commutative option, shared declaration site, all prototype bodies, no generics/blanket impls/owned arguments.

Limits: Direct latest and fixed-version retrieval failed; indexed Usage and Limitations were inspected. Historical lack-of-stable-trait-upcasting remark is not used as current Rust evidence; no installed/compiler compatibility test.

## Source D86

[Verus trait behavioral contracts](https://verus-lang.github.io/verus/guide/traits.html)

Inspected: Rolling Traits guide: trait requires/ensures inheritance, stronger implementation ensures, forbidden extra requires, Distance metric identity/symmetry/triangle proof obligations and P implementation.

Limits: Separate verifier/subset and its assumptions, not ordinary rustc enforcement; guide proof example read, not rerun or independently soundness-audited.

## Source D87

[libloading dynamic library lifecycle](https://docs.rs/libloading/latest/libloading/struct.Library.html)

Inspected: Displayed libloading 0.9.0: unsafe new/get, initialization/termination safety, Unix/Windows support, symbol signature/lifetime contract, close failure/no-op and ignored Drop errors.

Limits: No safe-code sandbox, stable Rust ABI or unconditional unload guarantee.

## Source D88

[abi_stable FFI plugin boundary](https://docs.rs/abi_stable/latest/abi_stable/)

Inspected: Displayed abi_stable 0.11.3 crate overview: cross-compiler Rust-to-Rust FFI, StableAbi layout checks, ffi-safe trait objects and explicit no-unloading scope.

Limits: Primary indexed crate description plus directly inspected RootModule API; restricted provider contract, not native Rust ABI stability.

## Source D89

[abi_stable root-module load checks](https://docs.rs/abi_stable/latest/abi_stable/library/trait.RootModule.html)

Inspected: 0.11.3 RootModule load_from_file/load_from_directory and Errors: invalid header, incompatible version/layout, open/symbol/initialization failures, cached root load and static-initializer warning.

Limits: Layout/version admission is not proof of behavioral compatibility or authority isolation.

## Source D90

[Hot reload and live-state limitations](https://docs.rs/hot-lib-reloader/latest/hot_lib_reloader/index.html)

Inspected: Displayed 0.8.2: reload events, host State example and serialization across reload; limitations on changed signatures/layouts, generic functions, globals and TypeId.

Limits: Provider/platform build required. Inspected API and targeted active-lock search did not qualify arbitrary frame migration or quiescence guarantees; no execution.

## Source D91

[Trait-object representation and dispatch](https://doc.rust-lang.org/reference/types/trait-object.html)

Inspected: Rolling Reference: one non-auto dyn-compatible base trait, lifetime bounds, unsized object behind pointer, data pointer/vtable and indirect method calls.

Limits: Representation description does not establish a cross-version plugin ABI or mandatory heap allocation.

## Source D92

[Visibility and restricted publication](https://doc.rust-lang.org/reference/visibility-and-privacy.html)

Inspected: Rolling Reference: private/public access, accessible paths and pub(in path)/pub(crate)/pub(super)/pub(self) restrictions.

Limits: Module-level visibility, not confidentiality from unsafe code or a capability security proof.

## Source D93

[Fallible conversion as construction](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)

Inspected: std 1.99.0 TryFrom: Result contract and GreaterThanZero(i32) example rejecting non-positive input.

Limits: Concrete fallible constructor pattern; external-effect rollback and allocation failure policy remain separate.

## Source D94

[Rust subtyping and variance](https://doc.rust-lang.org/reference/subtyping.html)

Inspected: Rolling Reference: lifetime/HRTB subtyping, variance table, composite field positions and conflicting-variance example.

Limits: Not general class subtyping or a provider-specific binary-layout guarantee.

## Source D95

[Nominal and structural Rust types](https://doc.rust-lang.org/reference/types.html)

Inspected: Rolling Reference: nominal struct/enum/union types, structural type categories, type-definition and recursive-type rules.

Limits: Structural tuples/arrays do not establish open-record row polymorphism.

## Source D96

[Rust inferred types](https://doc.rust-lang.org/reference/types/inferred.html)

Inspected: Rolling Reference: inferred type _ and surrounding inference; prohibition in item signatures.

Limits: No global principal-type generalization claim inferred from local placeholders.

## Source D97

[Rust trait, lifetime and higher-ranked bounds](https://doc.rust-lang.org/reference/trait-bounds.html)

Inspected: Rolling Reference: bound satisfaction, enabled operations, where clauses, for<'a> scope and call_on_ref_zero example.

Limits: Higher-ranked example quantifies lifetimes, not arbitrary type constructors or semantic laws.

## Source D98

[Associated type declarations, definitions and generics](https://doc.rust-lang.org/reference/items/associated-items.html)

Inspected: Rolling Reference, associated types: trait signatures, impl definitions, projections, generic parameters and required where clauses; inherent-impl/default restrictions.

Limits: Selected current rules, not stabilization of every historical GAT proposal feature.

## Source D99

[Unstable specialization](https://doc.rust-lang.org/unstable-book/language-features/specialization.html)

Inspected: Rolling Unstable Book: specialization feature, tracking issue 31844 and RFC 1210 link.

Limits: Unstable feature status; no current stable-Rust overlapping-impl permission.

## Source D100

[rustc monomorphization implementation](https://rustc-dev-guide.rust-lang.org/backend/monomorph.html)

Inspected: Rolling rustc development guide: collection of concrete generic instances, codegen units and consumer-crate instantiation.

Limits: Implementation account, not stable ABI, code-size or speed qualification.

## Source D101

[GAT type-constructor family encoding](https://rust-lang.github.io/rfcs/1598-generic_associated_types.html)

Inspected: RFC 1598, type-parameter associated constructors: PointerFamily, ArcFamily/RcFamily; restrictions on constructor bounds and higher-ranked type bounds.

Limits: Historical design example cross-checked against current associated-item rules; not all RFC aspirations are claimed stabilized.

## Source D102

[typewit equality witnesses](https://docs.rs/typewit/latest/typewit/)

Inspected: typewit 1.15.2: type witnesses, TypeEq and MessageWitness/message examples selecting a finite set of concrete types.

Limits: Library GADT-like equality evidence; not automatic native enum-result refinement or all possible types.

## Source D103

[Flux length-indexed refined vectors](https://flux-rs.github.io/flux/tutorial/05-vectors.html)

Inspected: Rolling Flux book, vectors: refined_by length, trusted opaque RVec API, non-empty pop obligation, rejected third pop and zeros dependent-result exercise.

Limits: External checker with trusted wrappers. The zeros exercise is intentionally incorrect, not an accepted verified implementation; no arbitrary-Rust completeness claim.

## Source D104

[Verus proof functions and proof blocks](https://verus-lang.github.io/verus/guide/proof_functions.html)

Inspected: Rolling Verus guide: requires/ensures lemma_min, proof blocks, ghost erasure and assert-by proof scoping.

Limits: Separate verifier pipeline, not rustc checking or an independent kernel audit.

## Source D105

[Verus trusted assumptions](https://verus-lang.github.io/verus/guide/tcb.html)

Inspected: Rolling Verus guide, primary indexed page text: assume, external_body, external specifications and external trait/function boundaries.

Limits: Indexed primary text inspected; no implementation or solver audit. Trusted assumptions can invalidate conclusions.

## Source D106

[Verus executable-function termination limits](https://verus-lang.github.io/verus/guide/exec_termination.html)

Inspected: Rolling Verus guide: spec/proof termination, exec decreases as a lightweight lint assuming callees terminate, exec_allows_no_decreases_clause.

Limits: Does not prove whole-program executable totality or all external-function termination.

## Source D107

[Verus decreases clauses](https://verus-lang.github.io/verus/guide/reference-decreases.html)

Inspected: Rolling Verus reference, primary indexed text: recursive SCC measures, decreases when/via and floor_log2 proof obligations.

Limits: Spec/proof rules; executable checking retains the separately documented lint limitation.

## Source D108

[Dialectic typed channel transitions](https://docs.rs/dialectic/latest/dialectic/struct.Chan.html)

Inspected: Dialectic 0.4.1 Chan: consuming send/receive/choice states, transport Result, call/split continuation and SessionIncomplete requirements.

Limits: State sequencing is not exact-use static enforcement, completion, deadlock freedom or transport reliability.

## Source D109

[linear_type runtime enforcement boundary](https://docs.rs/linear_type/latest/linear_type/)

Inspected: linear_type 0.8.0: Linear consumption, must_use, drop panic, explicit inability to detect all dropping statically and drop_unchecked feature.

Limits: Runtime panic/check configuration is not a statically enforced exactly-once type.

## Source D110

[Frunk coproduct subsets and remainders](https://docs.rs/frunk/latest/frunk/coproduct/enum.Coproduct.html)

Inspected: Frunk 0.5.0 Coproduct: Coprod! injection, missing/duplicate-type inference failures, CoproductSubsetter/subset and typed Target/Remainder example.

Limits: Generic tagged-alternative encoding; no native open-record row syntax or untagged union representation claim.

## Source D111

[Rust optional values and checked access](https://doc.rust-lang.org/std/option/enum.Option.html)

Inspected: std 1.99.0 Option: Some/None and unwrap panic contract.

Limits: Optional wrapper, not proof of raw-pointer validity or general non-null references.

## Source D112

[Rust namespaces](https://doc.rust-lang.org/reference/names/namespaces.html)

Inspected: Rolling Reference: type, value, macro, lifetime and label namespaces, qualifications and independent name reuse.

Limits: Naming mechanism, not independently compiled module signatures.

## Source D113

[Rust imports and re-exports](https://doc.rust-lang.org/reference/items/use-declarations.html)

Inspected: Rolling Reference: local import aliases, public re-exports and erroneous cyclic, unresolved or ambiguous re-export redirections.

Limits: A re-export cycle is not evidence for every form of intra-crate or crate-dependency cycle.

## Source D114

[Rust linkage and rlib metadata](https://doc.rust-lang.org/reference/linkage.html)

Inspected: Rolling Reference: crate output forms and rlib metadata consumed by later compiler/linker stages.

Limits: Crate-level mechanism; no stable cross-compiler metadata or native Rust ABI promise.

## Source D115

[Rust ownership and moves](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

Inspected: Rolling Book, inspected 2026-10-03: String assignment/use-after-move rejection, ownership transfer through calls and Copy contrast.

Limits: Safe checked Rust; this is not an exactly-once consumption or universal cleanup promise.

## Source D116

[Rust references, mutation and dangling references](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

Inspected: Rolling Book: change(&mut String), conflicting mutable/shared borrow examples, last-use regions and rejected dangle return.

Limits: Unsafe code retains obligations; alias existence and conflicting usable access are distinct.

## Source D117

[Rust UnsafeCell aliasing contract](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html)

Inspected: std 1.99.0 displayed: shared-reference interior mutability, unchanged mutable-reference uniqueness and data-race restrictions.

Limits: Documentation explicitly describes exact aliasing rules as still in flux; not a complete formal alias model.

## Source D118

[Rust reference and raw pointer types](https://doc.rust-lang.org/reference/types/pointer.html)

Inspected: Rolling Reference: shared/mutable references, non-Copy mutable references, raw-pointer liveness and unsafe dereference.

Limits: Raw pointer creation/copy does not establish validity, ownership or lifetime.

## Source D119

[Rust unsafe keyword obligations](https://doc.rust-lang.org/reference/unsafe-keyword.html)

Inspected: Rolling Reference: unsafe function caller obligations, unsafe block discharge and unsafe_op_in_unsafe_fn lint.

Limits: An explicit boundary records obligations; it does not prove them or grant external authority.

## Source D120

[bumpalo scoped arena allocation](https://docs.rs/bumpalo/latest/bumpalo/)

Inspected: bumpalo 3.20.3 displayed: chunk allocation, mass reset, no individual deallocation and no automatic Drop; boxed feature wrapper and arena-backed collections.

Limits: Third-party allocation discipline; reset does not run all stored destructors and allocation is not a fixed resource cap.

## Source D121

[scopeguard deferred scope cleanup](https://docs.rs/scopeguard/latest/scopeguard/)

Inspected: scopeguard 1.2.0: guard and defer! normal/unwinding examples, owned file sync_all scope-guard example.

Limits: Panic-abort bypasses the closure; file example deliberately discards sync_all failure, not a durability guarantee.

## Source D122

[Rust Drop failure semantics](https://doc.rust-lang.org/std/ops/trait.Drop.html)

Inspected: std 1.99.0: Drop::drop signature and Panics section, double-panic warning and considered-dropped value.

Limits: The page says panicking during unwinding will likely abort; no promise of error aggregation or async cleanup.

## Source D123

[Tokio task cancellation and cleanup](https://docs.rs/tokio/latest/tokio/task/index.html)

Inspected: Tokio 1.53.2, rt feature: task abort/yield cancellation, local destructors, waiting through JoinHandle, completion races and spawn_blocking exclusion.

Limits: Cancellation is scheduler/provider-specific; abort request is not completion and started blocking tasks cannot be aborted.

## Source D124

[Rust experimental AsyncDrop](https://doc.rust-lang.org/std/future/trait.AsyncDrop.html)

Inspected: std 1.99.0: nightly-only async_drop #126482, asynchronous drop, implicit invocation and deallocation after method completion.

Limits: The inspected API page does not qualify cancellation/masking of a suspended destructor; not credited as a stable cancellation-safe contract.

## Source D125

[gc crate tracing collector API](https://docs.rs/gc/latest/gc/)

Inspected: gc 0.5.1: thread-local Gc, GcCell, Trace/Finalize and force_collect on the current thread.

Limits: Third-party thread-confined collector, not a general Rust runtime requirement or a hard latency/memory bound.

## Source D126

[rust-gc tracing and finalization implementation guidance](https://github.com/Manishearth/rust-gc)

Inspected: Rolling upstream README inspected 2026-10-03: mark-and-sweep, concrete cyclic Foo/GcCell example, Trace derivation, Finalize versus Drop, resurrection and concurrency limitation.

Limits: Unpinned upstream guidance for the gc provider; unsound Trace/ignored fields and finalizer access rules remain user obligations.

## Source D127

[Rust Pin library contract](https://doc.rust-lang.org/std/pin/index.html)

Inspected: std 1.99.0: pinning versus compiler magic, Unpin escape, owned and borrowed pinned pointers and unsafe obligations.

Limits: Pin constrains movement of the pointee, not movement of the pointer; borrowed pinning is not independent ownership.

## Source D128

[Rust Rc and Weak](https://doc.rust-lang.org/std/rc/index.html)

Inspected: std 1.99.0: non-atomic shared ownership, last strong pointer drops value, downgrade/upgrade, Weak backing-allocation retention and strong cycles.

Limits: Single-threaded; strong cycles leak unless broken or handled by another collector.

## Source D129

[Rust Arc atomic reference counting](https://doc.rust-lang.org/std/sync/struct.Arc.html)

Inspected: std 1.99.0: atomic shared ownership, target_has_atomic pointer support, Send/Sync bounds and interior mutation requirements.

Limits: Atomic reference counts do not make an arbitrary payload thread-safe; no measured speed claim.

## Source D130

[Rust atomic access model](https://doc.rust-lang.org/std/sync/atomic/index.html)

Inspected: std 1.99.0: atomic integer/bool/pointer operations, per-operation Ordering, C++20-derived access model without consume, data races and mixed-size conflicts.

Limits: Target availability and operation ordering restrictions apply; atomicity alone is not a complete synchronization protocol.

## Source D131

[Rust volatile device reads](https://doc.rust-lang.org/std/ptr/fn.read_volatile.html)

Inspected: std 1.99.0: externally observable reads, separate allocated-memory and outside-allocation MMIO safety rules, alignment and non-trapping obligations.

Limits: Volatile is not atomic and does not synchronize threads; hardware side effects must obey the stated memory restrictions.

## Source D132

[Rust explicit representation and layout](https://doc.rust-lang.org/reference/type-layout.html)

Inspected: Rolling Reference: repr(C) struct offset algorithm, align and packed interactions, misaligned references and transparent representation.

Limits: repr(C) is target-dependent and does not make arbitrary field types FFI-safe; packed alone does not specify field order.

## Source D133

[Rust inline assembly contract](https://doc.rust-lang.org/reference/inline-assembly.html)

Inspected: Rolling Reference: asm! operands/register constraints/options and Rules for inline assembly, including preserved registers, no unwinding and target validity.

Limits: Compiler constraints are necessary but not sufficient; invalid assembly or false promises can cause undefined behavior.

## Source D134

[Rust embedded no_std execution](https://docs.rust-embedded.org/book/intro/no-std.html)

Inspected: Rolling Embedded Book: no_std/core environment, firmware entry/startup and lack of hosted standard-library facilities.

Limits: Target/platform startup and required runtime services remain application/toolchain obligations; not blanket portability.

## Source D135

[Rust atomic memory orderings](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)

Inspected: std 1.99.0: Relaxed, Release, Acquire, AcqRel and SeqCst variants and operation applicability; non-exhaustive enum.

Limits: Relaxed supplies atomicity without ordering; invalid ordering choices are not a synchronization protocol.

## Source D136

[Rust recoverable-error boundary](https://doc.rust-lang.org/book/ch09-00-error-handling.html)

Inspected: Rolling Book, Error Handling introduction inspected 2026-10-04: Result versus panic and explicit exception distinction.

Limits: Core error model, not an ecosystem absence survey.

## Source D137

[Rust Result and propagation](https://doc.rust-lang.org/std/result/index.html)

Inspected: std 1.99.0: Result variants, must_use warning and the question-mark operator examples.

Limits: Typed return alternative is not a checked declaration of panic families; warnings can be ignored.

## Source D138

[Rust causal errors](https://doc.rust-lang.org/std/error/trait.Error.html)

Inspected: std 1.99.0: Error::source and SuperError example.

Limits: Causal links are supplied by implementations, not automatically captured.

## Source D139

[Rust unwind interception](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html)

Inspected: std 1.99.0: catch_unwind, UnwindSafe, Notes and foreign-unwind/payload-drop cautions.

Limits: Only unwinding panics are caught; abort and foreign-unwind behavior have separate contracts.

## Source D140

[Rust process abort](https://doc.rust-lang.org/std/process/fn.abort.html)

Inspected: std 1.99.0: abnormal termination, destructor/buffer omissions and panic-hook distinction.

Limits: Not cleanup or recoverable failure.

## Source D141

[Corophage effect composition](https://github.com/romac/corophage)

Inspected: Rolling upstream README inspected 2026-10-04, dependency example 0.6.0: Effects/Program/Yielder, resume/cancel handlers, effectful composition and forwarding.

Limits: README scope is separate from retrieved 0.5.0 API. Encoded yields, not a prohibition on ordinary Rust I/O; no runtime qualification.

## Source D142

[Corophage typed program API](https://docs.rs/corophage/latest/corophage/struct.Program.html)

Inspected: Retrieved page identifies 0.5.0: generic Effs and Remaining, new/new_send, handle/handle_all subset removal, run only with CNil remainder.

Limits: Version differs from rolling README's 0.6.0 example. Generic carrier/handler bookkeeping is not whole-language effect checking.

## Source D143

[Verus mode separation](https://verus-lang.github.io/verus/guide/modes.html)

Inspected: Rolling guide inspected 2026-10-04: spec/proof/exec modes and call-permission matrix.

Limits: Checked ghost/spec subset, not a purity promise for arbitrary executable Rust; trusted assumptions remain.

## Source D144

[Capability-oriented Rust standard-library wrapper](https://docs.rs/cap-std/latest/cap_std/)

Inspected: cap-std 4.0.3 Overview: Dir relative filesystem authority, Pool network addresses and AmbientAuthority.

Limits: Explicit ambient-authority opt-in remains; this library does not remove other ambient APIs.

## Source D145

[Cocoon static information-flow prototype](https://github.com/PLaSSticity/Cocoon-implementation)

Inspected: Rolling research implementation README: Secret labels, MoreSecretThan, secret_block checks, trusted function allowlist and restricted macro/destructor behavior.

Limits: Nightly-dependent prototype for a supported confidentiality subset; no whole-Rust, side-channel or dynamic-label guarantee.

## Source D146

[Rust await expressions](https://doc.rust-lang.org/reference/expressions/await-expr.html)

Inspected: Rolling Reference: async-context restriction, IntoFuture/poll/Pin desugaring and Pending suspension; edition 2018 availability.

Limits: Language suspension does not select an executor or task cancellation policy.

## Source D147

[Rust Future polling contract](https://doc.rust-lang.org/std/future/trait.Future.html)

Inspected: std 1.99.0: poll, Pending/Ready, current Waker, inert futures and post-completion polling.

Limits: No default scheduler, progress deadline or universal cancellation-by-drop guarantee.

## Source D148

[Tokio task-local context](https://docs.rs/tokio/latest/tokio/task/struct.LocalKey.html)

Inspected: Tokio 1.53.2: scope/TaskLocalFuture, with/try_with, completion drop and reentrant-poll panic.

Limits: Context must be explicitly scoped; shared payload synchronization is not supplied by the key.

## Source D149

[Tokio bounded asynchronous channels](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)

Inspected: Tokio 1.53.2: bounded versus unbounded, disconnection and close-then-drain shutdown.

Limits: Capacity counts messages, not all payload/producer memory; unbounded channels do not backpressure.

## Source D150

[Tokio timeout contract](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html)

Inspected: Tokio 1.53.2: future-first polling, non-yielding timeout overrun, drop cancellation and timer-runtime panics.

Limits: Timeout is not preemptive execution termination or rollback of external work.

## Source D151

[Tokio task-set joining](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html)

Inspected: Tokio 1.53.2: drop aborts tasks, join_next example, shutdown abort-and-join, join_all failure behavior.

Limits: Explicit awaited shutdown/join is not an unconditional lexical child-lifetime guarantee.

## Source D152

[Rust safe concurrent transfer and sharing](https://doc.rust-lang.org/nomicon/send-and-sync.html)

Inspected: Rolling Rustonomicon inspected 2026-10-04: Send/Sync automatic derivation, unsafe implementation, Rc/UnsafeCell exceptions and Carton exclusivity example.

Limits: Safety relies on sound unsafe implementations; this is not deadlock freedom or isolation from ambient OS authority.

## Source D153

[Rust native thread lifecycle](https://doc.rust-lang.org/std/thread/index.html)

Inspected: Rust std 1.99.0 b940084d7: threading model, spawn/join, detached handles, main-thread termination and configurable stack size.

Limits: Target native-thread support; no universal termination or parent-child lifetime guarantee.

## Source D154

[Rust synchronous and buffered channels](https://doc.rust-lang.org/std/sync/mpsc/index.html)

Inspected: Rust std 1.99.0: FIFO MPSC, channel versus sync_channel including zero capacity, disconnection and thread example.

Limits: Process-local queues, not durable delivery; unbounded logical buffering is not a resource bound.

## Source D155

[Rust lock poisoning and guards](https://doc.rust-lang.org/std/sync/struct.Mutex.html)

Inspected: Rust std 1.99.0: lock/try_lock, RAII guard, Poisoning and into_inner; skipped panic detection cases.

Limits: Poisoning is advisory and cannot be relied upon for unsafe-code soundness.

## Source D156

[Rust condition-variable waits](https://doc.rust-lang.org/std/sync/struct.Condvar.html)

Inspected: Rust std 1.99.0: wait, wait_timeout, mutex release/reacquisition and spurious wakeup predicate requirement.

Limits: Wakeup/timeout does not establish application predicate truth.

## Source D157

[Ractor actor state and lifecycle](https://docs.rs/ractor/latest/ractor/)

Inspected: ractor 0.16.5: PingPong State/handle example, Supervision, prioritized Signals/Stop/SupervisionEvent/Messages.

Limits: Actor state can deliberately contain shared synchronized references; panic=abort bypasses supervision and pre_start failures occur before linking.

## Source D158

[Ractor configured supervision policies](https://docs.rs/ractor-supervisor/latest/ractor_supervisor/)

Inspected: ractor-supervisor 0.2.0: static/dynamic/task supervisors, OneForOne/OneForAll/RestForOne, restart modes, max_restarts/max_window meltdown and named spawn requirements.

Limits: Provider policy; meltdown is abnormal shutdown, not recovery from arbitrary corrupted persistent state.

## Source D159

[Rayon parallel iterator API](https://docs.rs/rayon/latest/rayon/iter/index.html)

Inspected: Rayon 1.12.0: par_iter/par_iter_mut examples, map/sum and collection operations, Try early exit and non-dyn-compatible iterator traits.

Limits: Concurrent API, not a measured speedup or fixed allocation/thread-count promise.

## Source D160

[Rust composable transactional memory](https://docs.rs/stm/latest/stm/)

Inspected: stm 0.4.0: atomically/TVar/Transaction, retry and or, transaction safety, panic abort and nested-atomically panic.

Limits: External effects and interior mutation are outside rollback; conflicts can starve and logs incur work.

## Source D161

[Restate Rust durable handlers](https://docs.rs/restate-sdk/latest/restate_sdk/)

Inspected: restate-sdk 0.12.1: SDK overview, Context journaling, virtual-object state, workflow run handler, error retry and ingress server requirement.

Limits: Separate Restate service/runtime; selected API page, not an operational durability or deployment audit.

## Source D162

[Restate Rust journaled effects](https://docs.rs/restate-sdk/latest/restate_sdk/context/trait.ContextSideEffects.html)

Inspected: restate-sdk 0.12.1: execution log/replay, run serialized results, deterministic RNG/UUID, retry_policy and immediate-await requirement.

Limits: Unrecorded external work can repeat; a completed journal result differs from an external action's exactly-once effect.

## Source D163

[Restate Rust distributed calls](https://docs.rs/restate-sdk/latest/restate_sdk/context/trait.ContextClient.html)

Inspected: restate-sdk 0.12.1: request-response/send clients, journaled retry, idempotency keys/scopes and object ordering.

Limits: Runtime proxies and storage are required; service errors and deadlocks are not erased.

## Source D164

[Restate deployment and replay compatibility](https://docs.restate.dev/services/versioning)

Inspected: Rolling Restate docs inspected 2026-10-04: immutable deployments, journal mismatch errors, state compatibility and pause/resume on a new deployment.

Limits: Endpoint pinning is not arbitrary state migration; reordered context operations can fail replay.

## Source D165

[Restate ingress deduplication window](https://docs.restate.dev/services/invocation/http)

Inspected: Rolling Restate docs: explicit Idempotency-Key, retained response default 24 hours/configuration, Restate 1.7 internal keys versus actual ingress deduplication.

Limits: Identity must be reused by callers; retention expiration and external side effects are separate boundaries.

## Source D166

[Kube resource reconciliation controller](https://docs.rs/kube/latest/kube/runtime/struct.Controller.html)

Inspected: Rolling kube API inspected 2026-10-04: runtime feature, owns/watches, run polling, reconcile/error_policy and requeue example.

Limits: Application reconciliation is required; retries and watches are not a convergence proof.

## Source D167

[Kube ConfigMap reconstruction example](https://github.com/kube-rs/kube/blob/main/examples/configmapgen_controller.rs)

Inspected: Rolling main example: ConfigMapGeneratorSpec.content copied into desired ConfigMap, controller owner reference, server-side Patch::Apply and requeue.

Limits: Concrete Kubernetes-provider construction; API errors/conflicts and persistent authority remain operational concerns.

## Source D168

[Stateright model checking boundary](https://docs.rs/stateright/latest/stateright/)

Inspected: Rolling API inspected 2026-10-04: Model/ActorModel, Checker, Property and always/eventually/sometimes predicates.

Limits: A checker framework is not an inspected closure/convergence proof for a stated Rust recovery protocol and arbitrary initial faults.

## Source D169

[Cackle build sandbox mechanism](https://github.com/cackle-rs/cackle)

Inspected: Rolling upstream README inspected 2026-10-04: Linux-only Cackle, bubblewrap build-script/filesystem/network sandbox, rustc/proc-macro sandbox.

Limits: Opt-in tooling, not Rust's default authority policy; proc-macro permissions share the rustc sandbox.

## Source D170

[Cackle sandbox configuration](https://github.com/cackle-rs/cackle/blob/main/CONFIG.md)

Inspected: Rolling CONFIG: Bubblewrap, per-build disable/network allowances, writable paths, environment and config-v2 rustc sandbox.

Limits: Relaxed policy can restore authority; process execution is not independently prohibited by the cited file/network controls.

## Source D171

[Rust enforced compile-time limits](https://doc.rust-lang.org/reference/attributes/limits.html)

Inspected: Rolling Reference: recursion_limit default128, type_length_limit substitutions and nightly -Zenforce-type-length-limit requirement.

Limits: Not a total CPU/memory/fuel budget for arbitrary procedural macro code.

## Source D172

[Rust declarative macro bindings](https://doc.rust-lang.org/reference/macros-by-example.html)

Inspected: Rolling Reference: matching/transcription, fragment substitution, mixed-site hygiene, separate invocation locals and $crate visibility.

Limits: Mixed-site hygiene is not fully hygienic resolution of every symbol; procedural macros have a different contract.

## Source D173

[Rust configuration-selected forms](https://doc.rust-lang.org/reference/conditional-compilation.html)

Inspected: Rolling Reference: cfg/cfg_attr, compiler-set and external options, conditional inclusion and Cargo feature convention.

Limits: Build configuration selection is not runtime reflection or dynamic loading.

## Source D174

[Gluon checked staged compiler pipeline](https://docs.rs/gluon/latest/gluon/compiler_pipeline/index.html)

Inspected: Direct rendered API identifies gluon 0.18.2: Typecheckable, TypecheckValue and ordered continuation to compilation/execution.

Limits: Indexed search advertised 0.18.4; claim is scoped to inspected 0.18.2 API and embedded Gluon, not typed quotation of arbitrary Rust.

## Source D175

[Rust declaration attributes](https://doc.rust-lang.org/reference/attributes.html)

Inspected: Rolling Reference: inner/outer attributes, metadata input, built-in/proc-macro/helper/tool kinds and unsafe attributes.

Limits: Compiler/tool interpretation; metadata is not automatically retained for runtime querying.

## Source D176

[Rhai embedded evaluation API](https://docs.rs/rhai/latest/rhai/struct.Engine.html)

Inspected: Rhai 1.26.1: eval/eval_with_scope return value/error, native registration and set_module_resolver.

Limits: Embedded Rhai rather than arbitrary Rust evaluation; exposed host functions and resolvers determine reachable authority.

## Source D177

[Rhai evaluation operation budget](https://rhai.rs/book/safety/max-operations.html)

Inspected: Rolling Rhai book: set_max_operations, zero/unlimited default, error on exceeding count and unchecked feature bypass.

Limits: Operation counts are coarse; a native function can consume unbounded time within one counted operation.

## Source D178

[Rhai safety escape hatches](https://rhai.rs/book/safety/index.html)

Inspected: Rolling book: resource/private-data threats, module loading, internals and unchecked features, documented panic boundary.

Limits: Not an OS isolation claim; unsafe host exposure can defeat intended protection.

## Source D179

[Bevy reflected and dynamic values](https://docs.rs/bevy_reflect/latest/bevy_reflect/)

Inspected: bevy_reflect 0.19.1: Reflect/PartialReflect, derive requirements, Struct::field, DynamicStruct.insert and dynamic-to-concrete conversion.

Limits: Opt-in reflectable representations; DynamicStruct is not the represented concrete Rust type.

## Source D180

[Serde serialization attributes](https://serde.rs/attributes.html)

Inspected: Rolling Serde guide: derived Serialize/Deserialize container/variant/field attributes, rename/default/deny_unknown_fields example.

Limits: Wire compatibility follows the chosen data format and attributes, not Rust's memory layout.

## Source D181

[Schemars generated JSON schema](https://docs.rs/schemars/latest/schemars/)

Inspected: Schemars 1.2.2: JsonSchema derive, schema_for, Serde attribute compatibility and less-precise schema_for_value.

Limits: Default schema dialect currently2020-12 can change; generated schema does not prove custom serializer equivalence.

## Source D182

[Rust runtime backtrace accuracy](https://docs.rs/backtrace/latest/backtrace/)

Inspected: backtrace 0.3 API: trace/resolve_frame, programmatic frames/symbols, missing unwind/debug information and unsupported-platform limitations.

Limits: Best effort under optimization/unwind metadata; corrupt unwind information can even cause native faults.

## Source D183

[Rust incomplete typed-context placeholder](https://doc.rust-lang.org/std/macro.todo.html)

Inspected: Rust std 1.99.0: placeholder passes type analysis, Foo typed-return example executes completed method while others remain todo, unconditional panic on reaching todo.

Limits: Partial incomplete-program support, not a typed-hole goal or resumable hole evaluation.

## Source D184

[Rust 1.99.0 release announcement](https://blog.rust-lang.org/2026/10/01/Rust-1.99.0/)

Inspected: Read 2026-10-12: release dated 2026-10-01; stabilized definition of C-ABI variadic functions ("C"/"C-unwind", `...` parameter of type VaList), naked variadic functions and listed library APIs.

Limits: Release announcement, not the normative Reference text; no execution.

## Source D185

[Rust 1.95.0 release announcement](https://blog.rust-lang.org/2026/04/16/Rust-1.95.0/)

Inspected: Read 2026-10-12: if-let guards in match arms (extending 1.88 let chains), guards not counted toward exhaustiveness; cfg_select! macro.

Limits: Release announcement; normative guard rules read separately in the Reference match chapter (D20). No execution.

## Source D186

[corophage 0.6.1 Program API](https://docs.rs/corophage/0.6.1/corophage/struct.Program.html)

Inspected: Read 2026-10-12 (docs.rs latest now resolves to 0.6.1): Program<'a, Effs, F, Remaining = Effs, Handlers = HNil, S = (), Mode = Inferred>; handle/handle_all remove handled effects with compile-time missing/duplicate checks; run only when Remaining is CNil, returning Result<Output, Cancelled>.

Limits: Third-party pre-1.0 crate; API documentation only, no execution or soundness audit.
