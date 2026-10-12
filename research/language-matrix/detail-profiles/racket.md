# Racket detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/racket.md) · [Detail owner](../details/racket.json)

Reviewed: 2026-10-12 UTC. Scope: Racket 9.3 (August 2026 release) with 9.3-labelled rolling Guide/Reference rechecked 2026-10-12; Typed Racket dialect and CS/BC differences identified (BC bundles no longer distributed since 8.18).

Explicit fine-grained claims; unlisted cells stay unknown. S sources reference the broad source-owned dossier, D sources add focused primary documentation. Dynamic protocols, library conventions and static guarantees are kept distinct. 2026-10-12 check: rechecked version statements and all F03/F04/F07/F12/F15/F23/F24 claims against current docs (spot fetches of Equality, interface, threads, effect-racket and release notes); no contradictions found, enriched F03.records (struct equal?/hash protocol, D74) and F03.pattern_matching (9.2 match change, D177); 11 priority unknowns left unknown for lack of a primary witness; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | Ordinary set! replaces the value in a local binding's location, separately from mutation of a referenced object; assignment to an imported identifier is rejected. | [D6](#source-d6), [S1](../profiles/racket.md#source-s1) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | partial | Importers cannot assign an imported binding, but its defining module may change it. A module identifier with no set! is constant under normal enforcement; ordinary let does not prohibit set!, and neither rule freezes a referenced object. | [D12](#source-d12), [D6](#source-d6) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Lexical binding resolves by source context; nested closures refer to the same location for that binding, not a caller's same-named local. Parameter values use a distinct dynamic mechanism. | [S1](../profiles/racket.md#source-s1), [D8](#source-d8) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | language | parameterize dynamically changes a parameter procedure's value for calls made within its extent and restores it on escape; the parameter identifier itself remains lexical. Returned closures do not capture the parameterized value, and parameterization is thread-local. | [D8](#source-d8) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Inner bindings may shadow outer ones; let bindings must be distinct and their initializers see the outer scope, while let* allows later same-named bindings and sequential visibility. | [D5](#source-d5) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | partial | let initializes before body use; letrec allocates all locations first and initializes left-to-right. Reading or assigning a still-uninitialized location raises exn:fail:contract:variable, including when reached through a branch. This is a dynamic check, not whole-program branch definite-assignment proof. | [D5](#source-d5) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | partial | A module identifier without set! is treated as constant and normally cannot be changed by redeclaration; compile-enforce-module-constants can relax that reflective restriction. Initialization can still occur at module instantiation: this is not a separate mandatory compile-time constant-expression category. | [D12](#source-d12), [S1](../profiles/racket.md#source-s1) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if evaluates only its selected branch; only #f is false and else is required. cond chains tests; when/unless select effect bodies. | [D3](#source-d3) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | and/or are syntax that omits later expressions once false/true respectively determines the result; they return an operand value, with empty and yielding #t and empty or #f. | [D3](#source-d3) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | A procedure application passes evaluated arguments to parameter bindings and returns the procedure's result values. Ordinary #%app checks arity and required/accepted keywords, raising exn:fail:contract on mismatch. | [D11](#source-d11), [S1](../profiles/racket.md#source-s1) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | partial | let/ec or call/ec supplies a named escape from a delimited function body with result values, valid only during its dynamic extent; there is no implied intrinsic return statement. Continuation barriers and dynamic-wind transitions constrain escapes and cleanup. | [D4](#source-d4) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Named let supplies self recursion and letrec supports mutually recursive local procedures. Premature access during initializer evaluation is checked; bounded continuation space requires a tail position, not merely a recursive call. | [D5](#source-d5), [S1](../profiles/racket.md#source-s1) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | Ordinary set! is an expression that updates the binding and produces void, not the assigned value. It can appear in a larger expression, whose own expected result/arity contract still applies. | [D6](#source-d6), [S1](../profiles/racket.md#source-s1) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | Ordinary #%app evaluates operator and all argument expressions left-to-right, even when keyword association differs from source order. let/letrec initializers also run left-to-right; macro-defined forms may prescribe different evaluation. | [D11](#source-d11), [D5](#source-d5) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | third_party | The separately required control package supplies while: test first, zero iterations if false, sequential body then repeat; its returned value is unspecified. This is not a claim that base Racket has a while keyword. | [D9](#source-d9), [D13](#source-d13) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | partial | control's until explicitly runs the body before testing, but its prose and example disagree on whether true repeats. Its tagged-begin example independently demonstrates body-then-test backward go. Post-test capability is documented; until polarity remains unqualified pending fixed-source inspection. | [D9](#source-d9), [D13](#source-d13) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | for can traverse in-range: default start 0, exclusive end, default step 1; explicit negative/fractional steps are documented. The range is a sequence provider, not C-style counter assignment; huge ranges still require proportional iterations and have no fixed runtime budget. | [S13](../profiles/racket.md#source-s13), [D7](#source-d7) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for traverses sequence values with fresh iteration bindings; adjacent clauses zip until the shortest ends, whereas for* nests. Guards and sequence callbacks can have effects; for returns void and collecting variants have their own allocation/results. | [D7](#source-d7), [S13](../profiles/racket.md#source-s13) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | The Guide's for over in-naturals is an unbounded sequence loop (its example escapes by error); in-naturals starts at a nonnegative exact integer and advances by one. It supplies no termination/resource bound. In contrast, for with no clauses runs once, not forever. | [S13](../profiles/racket.md#source-s13), [D7](#source-d7) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | #:break stops all sequence processing within the enclosing for form when its test succeeds; placement before or within the body determines effects already performed. It does not automatically exit a distinct outer for or close resources. | [D7](#source-d7) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | #:when and #:unless skip subsequent clauses/body for a candidate iteration, providing guarded continuation rather than an arbitrary mid-body continue statement. Effects before the guard and from obtaining sequence elements are not undone. | [D7](#source-d7) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | third_party | control's tagged-begin gives tags lexical scope and allows go to a tag in an outer tagged-begin; an outer completion tag can serve as a named exit. This is the documented tagged construction, not a label option of base for; tag dynamic extent is indefinite. | [D9](#source-d9), [D13](#source-d13) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | third_party | In a control tagged-begin loop, return supplies its argument as the whole form's value; the manual also wraps begin/goto with let/ec to return a value. This is provider/continuation-delimited construction, not a value parameter on #:break. | [D9](#source-d9), [D4](#source-d4) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | language | The evaluation model guarantees that a tail-position expression shares its enclosing continuation, giving the documented asymptotic space property. This covers tail procedure calls, including mutual recursion, but does not bound growing arguments, retained data, or non-tail recursion. | [S1](../profiles/racket.md#source-s1), [D5](#source-d5) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | Separate for forms can nest with their own lexical bindings and #:break targets; for* instead nests clauses inside one form, whose #:break exits that whole form. Named outer control requires a separate escape/tag mechanism, not inference from nesting alone. | [D7](#source-d7), [D9](#source-d9) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | partial | Base #:final limits remaining iteration; it is not an exhaustion-only else. control's dotimes has a syntactically separate final result expression for normal completion, but no integrated break/else protocol; nonlocal escapes use continuation rules, and that final expression is not an unconditional cleanup guarantee. | [D7](#source-d7), [D9](#source-d9), [D4](#source-d4) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | Typed Racket occurrence typing tracks predicate/type facts; Rosette checks user assertions under assumptions, with explicit finitization/bitwidth limits. These two inspected routes do not establish a supplied combined loop-invariant and progress-checking mechanism. Before B4/B6 proof use, inspect a versioned invariant/variant example and its termination assumptions; do not treat bounded unsat as unbounded proof. | [S12](../profiles/racket.md#source-s12), [D10](#source-d10) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | third_party | control supplies tagged-begin/go with distinct lexical tags, indefinite tag extent and outer-tag transfers, plus begin/goto labels. These macro/continuation mechanisms are not unrestricted jumps into arbitrary source scopes; the inspected manual provides no general initialization-safety checker. | [D9](#source-d9), [D13](#source-d13) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | struct declares a named product with constructor, predicate and field accessors. Fields are immutable unless declared mutable; guards check values at construction, not a static field type system. Transparent/prefab/subtype options change observability and identity rules. 2026-10-12: equal? on instances of the same transparent (inspectable) structure type compares fields with equal?, while opaque types fall back to eq?; gen:equal+hash/gen:equal-mode+hash let a type supply equality plus primary/secondary hash procedures that must agree with it (not checked). | [D14](#source-d14), [D74](#source-d74) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | standard_library | Pairs contain two arbitrary values; vectors are heterogeneous positional products with fixed extent. These are representations, not a distinct statically typed tuple syntax. | [D1](#source-d1), [D18](#source-d18) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | partial | PLAI's define-type declares alternatives with separately contracted payload fields and generated constructors/predicates/accessors. Payload contracts run dynamically. This is #lang plai/plai-lib, not a closed native base-Racket ADT or a blanket Typed Racket guarantee. | [D17](#source-d17) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | partial | PLAI define-type permits zero-field variants, supplying a finite declared family of named alternatives. Constructors still create variant values; singleton identity and base-Racket enum syntax are not implied. | [D17](#source-d17) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | racket/match binding forms decompose lists, vectors and structures into lexical bindings; failed matching is an error, not a static type proof. Structure patterns need the corresponding structure information binding. | [D15](#source-d15), [D14](#source-d14) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | racket/match tries clauses in order against structural patterns and evaluates the first successful body. No matching clause raises exn:misc:match?; ordered fallthrough is not static coverage checking. Racket 9.2 changed match so repeated pattern variables under ... must match equal values; this may change older programs. | [D15](#source-d15), [D177](#source-d177) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | PLAI type-case reports missing declared variants at expansion when there is no else, and rejects unreachable else after every variant is covered. This resolves only the named PLAI datatype mechanism; general racket/match patterns remain dynamically checked. | [D17](#source-d17), [D15](#source-d15) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | A #:when expression restricts a matched clause using its bindings. Guard code must not mutate the matched object before failing; effects are not rolled back. | [D15](#source-d15) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Lists have a concrete recursive definition: null or a pair whose cdr is a list. Structure fields can also hold structures; cyclic immutable pair graphs require the documented reader/graph mechanism rather than ordinary forward references. | [D1](#source-d1), [D14](#source-d14) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | struct-copy constructs a fresh outer structure, reusing unreplaced fields and evaluating replacements left-to-right. It is shallow; copying a subtype through a supertype identifier produces that supertype and can discard subtype fields. Wrong-instance input fails. | [D16](#source-d16) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | An or pattern combines alternatives in one arm; each alternative must bind the same identifiers. This binding rule does not prove coverage or make embedded computations pure. | [D15](#source-d15) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | language | app computes values to match and match expanders hide representation. Embedded matching procedures may run more than once or in arbitrary order; consumers cannot assume once-only effects or automatic inverse views. | [D15](#source-d15) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | Vectors have fixed extent and constant-time indexed access, length and update; mutable and immutable forms differ. Mutable vector elements may be heterogeneous references, so fixed extent says nothing about deep immutability. | [D18](#source-d18) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | data/gvector is a mutable growable indexed vector: append has amortized cost proportional to appended values; middle insertion/removal shifts elements linearly. Traversal can observe mutations; snapshot via gvector->vector when needed. It is not thread-safe, and growth still needs resources. | [D23](#source-d23) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | in-vector supplies start/stop/step traversal of an existing vector without eager copying or ownership transfer. It is a sequence view, not a new owning random-access array; mutations can be observed and invalid ranges raise contract errors. | [D19](#source-d19) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | standard_library | math/array represents shape as a vector of nonnegative extents, rank as its length and indexes per axis. General Arrays compute elements; Mutable-Array specifically stores a vector. Index errors are checked. Slicing/strictness can compute or materialize, so contiguous zero-copy storage is not universal. | [D28](#source-d28), [D29](#source-d29), [D30](#source-d30) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | standard_library | Ordinary lists are immutable cons pairs linked by cdr to another list or null; mutable pairs are a separate representation. | [D1](#source-d1) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | third_party | double-linked-ring explicitly implements a doubly linked circular representation, traversed with next!/prev! from a current element. Removal advances the current position; empty operations can fail. This is a separate package, not merely a type named List. | [D26](#source-d26) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | The struct field mechanism and double-linked-ring representation were inspected, but neither inspected contract establishes user-embedded hooks plus unlink/ownership/lifetime obligations. An embedded-node construction remains unqualified; inspect a concrete provider's hook implementation and deletion protocol before using it. | [D14](#source-d14), [D26](#source-d26) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | standard_library | cons allocates a new immutable head sharing the old cdr tail, preserving earlier list versions. Elements may still reference mutable objects. | [D1](#source-d1) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Racket provides mutable/immutable hash tables with eq?, eqv?, equal? or equal-always? key policies. Immutable operations are O(log N), described as effectively constant only under bounded address-space reasoning; hashing a compound key can cost its size. Mutating equal?-based keys makes lookup unpredictable. | [D21](#source-d21) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | data/skip-list is a mutable ordered dictionary with probabilistic expected O(log N) lookup/update under constant-cost comparison. Its key-domain comparator must order admitted keys consistently; mutating keys or using it concurrently is unsafe. This is not a hash map or worst-case-balanced-tree guarantee. | [D24](#source-d24) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | racket/set offers hash sets with explicit equality modes and mutable/immutable variants, plus generic/list implementations. Hash-set identity follows the chosen comparison; immutable operations inherit logarithmic structure costs, and mutable elements can undermine key assumptions. | [D22](#source-d22) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | third_party | pfds/deque/bankers provides persistent insertion/removal at both ends using lazy memoized structure, with amortized O(1) end operations. head/last/tail/init fail on empty input. This selected package contract is not a provider-wide correctness or worst-case-latency guarantee. | [D27](#source-d27) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | data/heap orders a mutable heap by a supplied comparator. Minimum lookup is constant time; insertion/removal of minimum is logarithmic. Empty minimum access fails; the heap is not thread-safe and callback cost is additional. | [D25](#source-d25) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | Ordinary indexed operations check argument types and bounds; vector-ref failures are contract errors. unsafe-vector-ref/set! omit these protections and can crash or corrupt memory if preconditions fail. Unsafe availability is also inspector-restricted, not a safe optimization promise. | [D20](#source-d20) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | There is no universal iterator rule: hash traversal during mutation may fail, skip or duplicate entries; gvector traversal sees changing contents. Deleted skip-list positions reject key/value access but can advance. None of these contracts makes concurrent mutation or compound traversal atomic. | [D21](#source-d21), [D23](#source-d23), [D24](#source-d24) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | make-vector repeats the same supplied value, sharing mutable referents. The documented for/vector construction evaluates its body per produced element for independently computed values; allocation can still fail. | [D18](#source-d18) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | vector-sort! mutates the selected vector range and is stable. In-place describes the destination, not zero allocation; the inspected contract supplies no rollback after comparator/key failure or universal workspace bound. | [D18](#source-d18) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | vector-sort produces a fresh sorted vector for the selected range, leaving source slots unchanged. Referents are shared, and callbacks can independently mutate reachable state; this is not a transaction. | [D18](#source-d18) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | List sort and vector sorting preserve relative order of equal keys when given the required strict comparison. Non-strict <= is not a valid replacement. | [D1](#source-d1), [D18](#source-d18) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | data/heap documents heap-sort! and Racket documents stable vector sorting, but inspected contracts did not jointly establish permitted equal-key reordering and auxiliary-space bounds. Upstream heap/sort source retrieval failed. Verify a fixed implementation before claiming a resource-bounded unstable option. | [D25](#source-d25), [D18](#source-d18) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | sort's #:key is normally recomputed during comparisons; #:cache-keys? #t evaluates it exactly once per element. Caching changes allocation and effect timing. | [D1](#source-d1) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | sort requires a strict comparator; non-strict ordering destroys its stability premise and NaN comparisons can yield surprising results. Comparators and keys are user code, not automatically pure or total. | [D1](#source-d1) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | member scans for the first matching element, returning the remaining list tail or #f. The equality procedure is selectable. | [D1](#source-d1) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | partial | Racket hosts SRFI-43's vector-binary-search specification: an ordered vector and signed comparison yield a matching index or #f. No first-duplicate guarantee was established. The wrapper retrieval failed, so installed srfi/43 implementation, logarithmic bound and resource behavior remain unqualified. | [D32](#source-d32) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | standard_library | Skip-list strict/inclusive predecessor and successor iterators locate ordered insertion boundaries, including for absent keys; expected logarithmic costs assume constant comparison. These are unique-key dictionary positions, not duplicate-array insertion indexes; failed boundary searches return #f. | [D24](#source-d24) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | partition returns two stable lists and calls its predicate once per element. It allocates result structure rather than rearranging the source; callback effects remain visible. | [D1](#source-d1) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | partial | math/statistics unweighted quantile uses quickselect for the documented rank and median uses the midpoint quantile; weighted input instead sorts samples. This avoids a blanket full-sort claim, but the inspected contract does not establish worst-case time/workspace or an in-place nth-element API. | [D31](#source-d31) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | remove-duplicates performs global deduplication, retaining the first representative in original order under its equality/key policy. It is not merely adjacent-run removal. | [D1](#source-d1) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | Bytes are fixed-length sequences of integers 0..255, distinct from scalar-character strings; mutable and immutable variants exist. No character encoding is implied by arbitrary bytes. | [D35](#source-d35) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | standard_library | Strings contain Unicode scalar characters, excluding surrogate code points; this abstract representation is not an external UTF encoding. UTF-8 conversion is explicit, and input-port decoding can replace malformed bytes. | [D33](#source-d33), [D35](#source-d35), [D36](#source-d36) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | standard_library | Strings are sequences of characters, and each character is a Unicode scalar; traversal does not expose UTF-16 halves. Combining sequences still contain multiple scalars. | [D33](#source-d33), [D34](#source-d34) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | standard_library | string-grapheme-span/count and char-grapheme-step provide segmentation. Racket 9.2 declares Unicode 17.0 data. A restricted span assumes its start is a boundary and can truncate a cluster at end. | [D33](#source-d33), [D34](#source-d34), [D37](#source-d37) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | standard_library | Explicit string-normalize-nfc/nfd/nfkc/nfkd operations are supplied. Storage and equality do not automatically normalize; an already-normal string may be reused. | [D34](#source-d34) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | standard_library | scribble-text-lib supplies #lang scribble/text with @ expression escapes, witnessed by variable/function insertion. It changes reader/output behavior rather than ordinary string literals; void/#f produce no output, and expressions retain effects and failures. | [D38](#source-d38) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | racket/format offers ~a width/padding/truncation and ~r radix, fractional precision and notation. Width counts characters, not display columns. Invalid width combinations fail; formatting callbacks may run and allocate. | [D34](#source-d34) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | Built-in regexp/byte-regexp and Perl-like pregexp/byte-pregexp support distinct syntax, including backreferences and graphemes. Mixed text/byte input uses UTF-8 and can change index units. No universal linear-time, memory or hostile-pattern bound is established. | [D39](#source-d39) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | standard_library | integer->integer-bytes and integer-bytes->integer select 1/2/4/8-byte width, signedness and endian order; out-of-range values or invalid buffer bounds fail contracts. real->floating-point-bytes and its inverse use 4/8-byte IEEE formats. Set endian explicitly rather than accepting the native default. | [D44](#source-d44) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | substring uses scalar-character offsets, inclusive start/exclusive end; invalid ordering or bounds raises a contract exception. It produces a fresh mutable string, not a grapheme view. | [D34](#source-d34) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | racket/string string-find (added 8.15.0.7) returns the first scalar-character position or #f for no literal match. No implicit normalization or locale collation is performed. | [D34](#source-d34) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | string-split returns a list, default whitespace regex with trimming enabled; a trimmed-empty input yields no fields. Disabling trimming preserves edge empties. string-join assembles text using explicit separators; materialized output consumes storage. | [D34](#source-d34) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | string->number accepts a whole numeric datum without surrounding whitespace, radix 2..16 and overriding radix prefixes; default failure is #f. Exact integers grow with storage; decimal exactness is configurable. number->string supports exact radices 2/8/10/16, inexact only 10. These are reader-oriented, not locale formatting; ~r precision can lose information. Finite double printing is constrained to read back equal under the matching reader mode. | [D44](#source-d44), [D34](#source-d34), [D49](#source-d49) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | partial | string-locale<? uses current-locale and host locale facilities, separately from scalar comparison. Named locale availability and collation data depend on the platform; no portable natural-language data version was established. Pin a host/provider and its data before reproducible ordering is claimed. | [D34](#source-d34), [D36](#source-d36) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | standard_library | bytes->string/utf-8 raises on malformed input by default, or uses a supplied replacement character; Latin-1 decoding is total. bytes-open-converter names encodings and can return #f. bytes-convert reports consumed count and complete/continues/aborts/error; callers must handle partial input, output limits and bytes-convert-end. Policies/availability beyond documented encodings are provider-specific. | [D35](#source-d35) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | standard_library | net/base64 supplies MIME encoding into new bytes, '=' padding and default CRLF line wrapping. Inspected rolling implementation decoding skips nonalphabet bytes, stops at first '=', and ignores residual incomplete bits; it is not strict canonical/padding validation. Streaming termination can leave unread suffix input; do not treat successful decode as whole-message validation. | [D40](#source-d40), [D41](#source-d41) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | Fixnums are signed two's-complement values: 30 or 31 bits on 32-bit platforms, 61 or 63 on 64-bit, depending on Racket variant. Generic exact integer arithmetic is not confined to that fixnum width. | [D42](#source-d42) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | partial | Unsigned 8/16/32/64-bit values can be explicitly packed/unpacked with integer byte conversions; arithmetic then uses ordinary exact integers. This is fixed-width storage with range checks, not a separately qualified unsigned scalar arithmetic domain. | [D44](#source-d44) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | standard_library | racket/fixnum fx+, fx-, fx*, fxquotient and related safe operations raise exn:fail:contract:non-fixnum-result when the result is outside fixnum range. This differs from generic exact arithmetic, which can allocate a bignum, and from unsafe operations. | [D43](#source-d43), [D42](#source-d42) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | standard_library | fx+/wraparound, fx-/wraparound, fx*/wraparound and fxlshift/wraparound discard bits outside the platform fixnum representation, interpreting the retained high bit as sign. The width is variant dependent; shift-count contracts still apply. | [D43](#source-d43), [D42](#source-d42) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | Investigated safe/wrapping fixnum contracts and math/base arithmetic/error APIs; neither inspected route establishes endpoint-saturating integer arithmetic. Exact arithmetic plus an imagined clamp is not a documented witness. B2 must not infer saturation; next check a named provider with endpoint and intermediate-overflow contracts. | [D43](#source-d43), [D48](#source-d48) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | language | Exact integers use arbitrary precision beyond fixnum range, limited by available storage. Arithmetic can allocate and its cost grows with operand magnitude; exactness is not a resource or latency guarantee. | [D42](#source-d42) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Flonums are normally IEEE double precision; single precision is conditional on single-flonum-available? and reader configuration. Infinities, signed zero and NaN exist; numerical = differs from eqv? for signed zero/NaN. Inexact division and exact zero division have different exceptional behavior. | [D42](#source-d42) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | third_party | scramble-lib decimal (APIs added 0.4) stores exact unscaled integer and decimal scale. decimal-adjust and real->decimal round to decimal places, including ties-to-even examples; NaN/infinity conversion fails. decimal+, decimal- and decimal* preserve documented scales, but mixed-real arithmetic can be nonassociative and noncommutative. No complete decimal division surface is claimed. | [D45](#source-d45) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | language | Exact rational arithmetic retains numerator/denominator precision, subject to storage and growing computation cost. Exact division by zero fails; introducing inexact operands can leave this exact domain, and irrational mathematical results can be inexact. | [D42](#source-d42), [D44](#source-d44) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | language | The numeric tower supplies exact or inexact complex values and arithmetic, with make-rectangular/make-polar and real/imaginary projections. Polar/trigonometric construction can be inexact; an exact zero imaginary part collapses to a real value. | [D42](#source-d42), [D44](#source-d44) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | Investigated racket/flonum vectors and ffi/vector homogeneous C-compatible storage. Neither inspected contract exposes a qualified SIMD instruction/lane operation surface; compact arrays or faster scalar access do not prove SIMD. B2 needs a named backend/provider, lane types and fallback/target contract before qualification. | [D46](#source-d46), [D47](#source-d47) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | standard_library | arithmetic-shift uses conceptually infinite two's-complement exact integers: negative counts shift right with sign extension, nonnegative counts left; counts are not masked to machine width. Huge left shifts can exhaust resources. Fixnum shifts instead impose count/result bounds, with separate wraparound and logical-right APIs. | [D44](#source-d44), [D43](#source-d43) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | partial | sqrt/expt/log and trigonometric functions accept the numeric tower, including complex results; sqrt of an exact rational square stays exact. log of exact zero and selected exact-zero powers raise divide-by-zero. Most transcendental results are inexact, and this generic contract does not establish a uniform precision bound across implementations. | [D44](#source-d44) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | partial | math/statistics provides mean/variance and O(1)-space running statistics. Empty running mean/variance are NaN; bias defaults #f, while #t applies count-based sample correction (weighted counts need care). Running outputs are flonums. A universal accuracy bound and all degenerate weight/count cases were not established; qualify those before numeric equivalence claims. | [D31](#source-d31) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Base Racket procedures are ordinary values: lambda produces one, and it can be stored, passed or returned. Procedure identity, arity and keyword acceptance remain observable; being a procedure does not certify purity or an arbitrary argument/result contract. | [D50](#source-d50), [S1](../profiles/racket.md#source-s1) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | lambda forms an anonymous procedure with a lexical body; case-lambda chooses the first clause accepting the positional arity. Unlike lambda, case-lambda does not directly support optional or keyword formals. Unsupported call arity or keywords raise a contract exception. | [D50](#source-d50) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | A lambda free identifier refers to the location visible at its definition, not the caller's lexical bindings. Each invocation creates fresh argument locations. Closures can therefore share an outer location while separate enclosing invocations get distinct locations. | [D50](#source-d50), [S1](../profiles/racket.md#source-s1) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | set! can change a captured lexical location; other closures referring to that location observe its new value. This differs from replacing a closure or mutating an object stored there. The language's location model supplies no multi-step synchronization guarantee for a read/compute/write callback. | [D50](#source-d50), [S1](../profiles/racket.md#source-s1) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Lexical procedures can be returned as values and retain access to their definition's locations after the enclosing call returns. Reachable captured values remain usable under Racket's garbage-collected object model. This is not deterministic resource release or a bound on retained environments. | [D50](#source-d50), [S1](../profiles/racket.md#source-s1) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Procedures may accept and return procedures; compose and map are concrete higher-order APIs. Arity/keyword compatibility and API contracts are checked dynamically in base Racket. This does not claim Typed Racket static guarantees, callback purity, or that user callbacks cannot raise or escape. | [D50](#source-d50), [D51](#source-d51), [D1](#source-d1) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | standard_library | racket/function curry and curryr return procedures accumulating positional arguments in opposite directions; curry also accumulates required keywords (since 7.0.0.7). Invocation depends on the target's accepted arities, so a variadic target's first application can remain a partial result rather than immediately execute. | [D51](#source-d51) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | partial | Experimental contract-etc-lib documents an apply-at-most-once/c construction using apply/c and a captured counter: a second attempted call violates the contract. This is a runtime wrapper, not a statically consumed callable type or an exactly-once obligation. The sample's counter has no concurrent-call qualification; raw aliases outside the boundary remain distinct. | [D53](#source-d53) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | language | call/cc captures a reusable prompt-delimited continuation; applying it replaces unshared current frames and runs dynamic-wind exit/entry thunks. Composable continuations instead append frames. Missing prompts or intervening barriers can reject capture/resumption; call/ec is limited to dynamic extent. Continuations may cross threads, but that does not make captured mutable state synchronized. | [D4](#source-d4) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | sequence-generate returns more? and next thunks; next raises a contract exception after exhaustion and can return multiple values per element. A sequence may have shared state: traversals of one port are not independent, and even more? can consume/cache an element. This is a protocol, not a replayable snapshot guarantee. | [D19](#source-d19) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | standard_library | racket/generator suspends at yield; the next call resumes that point and supplies yield's result values. Formals exclude optional/keyword arguments. Returning enters done state: later zero-argument calls repeat final results. in-generator excludes the final return from traversal and needs correct element arity. Suspension alone supplies no abandonment cleanup. | [S14](../profiles/racket.md#source-s14) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | racket/stream stream-cons delays first/rest independently unless #:eager is selected; first forcing memoizes the first value. Failed or self-recursive forcing causes contract errors on later attempts. stream->list fully realizes and cannot terminate on an infinite stream. Holding stream heads can retain realized data; laziness is not a fixed memory budget. | [D52](#source-d52) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | language | for/list and for/vector collect traversal results; parallel clauses stop at the shortest sequence, while for* and guard-separated clauses nest. #:when/#:unless filter and #:break/#:final bound further traversal. Sequence expressions run left-to-right and callbacks can have effects. Collection construction is distinct from lazy for/stream, and no universal zero-allocation claim follows. | [D7](#source-d7), [D52](#source-d52) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | constructible | The async-channel manual's server construction loops in a Racket thread, fetching each next command with async-channel-get, which blocks that thread until an element arrives, and terminates on a quit sentinel. This is documented channel-driven traversal, not an async-next protocol. Default channel buffering is unbounded; bounded buffers backpressure puts, and early consumer exit does not cancel a producer. | [D56](#source-d56) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | partial | Stopping for/in-port or abandoning a suspended generator does not by itself establish a resource-close contract. File ports require explicit closure; call-with-input-file* closes on leaving its dynamic extent, including continuation escape/abort. Protect the consumer's whole traversal there. A yielded continuation can leave a protected extent and close its port before later resumption; dynamic-wind is not a generator finalization protocol. | [D58](#source-d58), [D4](#source-d4), [S14](../profiles/racket.md#source-s14), [D19](#source-d19) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | third_party | qi-lib's qi/list flow pipeline explicitly fuses supported list operations. Its filter-then-map witness traverses input once and omits the intermediate filtered list, but still constructs the output. Interleaving changes callback effect order versus ordinary Racket filter then map. This is Qi compiler/library scope, not automatic fusion of arbitrary base streams or measured speed. | [D54](#source-d54), [D55](#source-d55) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | map eagerly calls its procedure from first to last and materializes a result list; multiple input lists must have equal length and the callback must accept their count. stream-map instead constructs a lazy stream. User exceptions/effects remain observable; neither mechanism establishes zero allocation or rollback of earlier callback effects. | [D1](#source-d1), [D52](#source-d52) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | filter evaluates its predicate first-to-last and returns a list of the elements producing a non-#f result. stream-filter provides a lazy alternative; demanding an output can require scanning a long prefix before a match. Predicate effects/failure and retained stream heads must be accounted for separately from result order. | [D1](#source-d1), [D52](#source-d52) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | foldl traverses left-to-right with init as the final callback argument; empty inputs return init. foldr traverses right-to-left. The manual bounds foldl's traversal space as constant and foldr's as proportional to list length, excluding callback space. stream-fold uses accumulator-first instead; these APIs do not promise parallel reassociation. | [D1](#source-d1), [D52](#source-d52) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | lambda can declare keyword-associated parameters and callers supply the declared #:keyword independent of positional order. Positional identifiers do not automatically become names accepted by callers. Unknown, missing required or incompatible keywords cause a contract exception. | [D50](#source-d50) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Optional positional [id default-expr] and keyword [id default-expr] bindings evaluate their default only when the argument is omitted. New locations/defaults are filled in declaration order, like let*, in the procedure's lexical environment, so later defaults can use earlier bindings. A supplied #f is not omission. | [D50](#source-d50) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | lambda rest formals gather extra non-keyword arguments into a list; an identifier-only form gathers all positional arguments. Values are dynamically typed unless a separate contract/type layer constrains them. Rest does not absorb arbitrary unknown keyword arguments; case-lambda offers separate positional arities. | [D50](#source-d50) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | standard_library | apply supplies explicit leading values followed by a list's elements as positional arguments, with explicit keyword arguments supplied separately. The target must accept the resulting count and keywords or a contract exception is raised. This is list spreading, not implicit spreading of arbitrary sequences or flattening nested elements. | [D51](#source-d51) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | language | A lambda formal #:key id requires that argument by keyword, and #:key [id default-expr] makes it optional by keyword. A positional argument cannot fill that named slot; missing a required keyword raises a contract exception. case-lambda and generator formals have narrower facilities. | [D50](#source-d50), [S14](../profiles/racket.md#source-s14) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | language | values returns zero or more distinct result values, not a tuple object. call-with-values passes them as arguments to a receiver, and let-values/define-values bind them. A receiving context with incompatible arity fails; APIs expecting one value do not automatically package several results into a list. | [D57](#source-d57), [S1](../profiles/racket.md#source-s1) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | racket/class class/class* declares per-object fields, initialization and methods. Classes are first-class values, with one implementation superclass; this facility is included in #lang racket but not racket/base alone. | [D59](#source-d59) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | new supplies named initialization arguments; init defaults and class-body initialization run with a required superclass initialization. Missing/unconsumed initialization arguments and failed initialization raise errors; this is not an automatically transactional rollback of initialization effects. | [S4](../profiles/racket.md#source-s4), [D59](#source-d59) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Class-local define bindings and private methods hide implementation names from ordinary clients; field declarations expose accessors. Local member names can act as capabilities. Reflection remains inspector-controlled, so ordinary privacy is not secrecy against privileged inspectors. | [S4](../profiles/racket.md#source-s4), [D65](#source-d65) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | A module can keep an opaque struct's constructor/accessors unexported and expose selected operations. Ordinary clients then use values without representation access; transparency/prefab and privileged inspectors change that boundary. Opaque does not mean unforgeable across every authority level. | [D67](#source-d67), [D14](#source-d14) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | partial | Immutable structure fields and immutable containers preserve value contents without assignment-time copies, but bindings can alias objects and immutable structs may contain mutable boxes. Passing or assigning a class instance does not clone its state; independence requires an appropriately immutable reachable representation. | [D14](#source-d14), [D74](#source-d74), [D65](#source-d65) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | standard_library | eq? distinguishes identity from structural equal?; for class objects, object=? tracks the same new allocation even through contracts, where eq? can differ. Equality customizations do not replace this identity test. | [D65](#source-d65), [D74](#source-d74), [D67](#source-d67) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Fields and private bindings can hold component objects without deriving from them. The Guide's fish/pond member-capability construction and the surrogate host's private delegate are concrete containment witnesses; contained mutable components remain shared references. | [S4](../profiles/racket.md#source-s4), [D64](#source-d64) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | send selects a named receiver method; this, inherit and super address receiver/inherited behavior. A missing method can fail at invocation, while inherit checks superclass availability when constructing the class. Ordinary method names are not freely extracted as procedure values. | [S4](../profiles/racket.md#source-s4) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | constructible | The Guide's val2 and define-get/put-id use identifier/assignment transformers: reading the identifier calls a getter and set! calls a setter. This is a concrete field-like macro construction, not a built-in object-dot property declaration; getter/setter effects are ordinary procedure effects. | [D69](#source-d69) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | partial | define-generics can supply defaults for preexisting kinds such as strings outside those types' declarations; mixins create new enriched subclasses. Defaults belong to the new generic declaration, and neither witness proves arbitrary methods can be injected into an already existing class/interface pair. | [D61](#source-d61), [S4](../profiles/racket.md#source-s4) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | third_party | Algebraic Racket's Eq class defines == and /= with explicit instances such as StringEq and NumberEq. with-instance/instantiate chooses the lexical implementations and checks minimal required members; this is a separate package's binding-based operator facility, not automatic overloading of base +. | [D68](#source-d68) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | language | case-lambda chooses the first clause accepting the supplied positional arity and fails if none matches. It does not dispatch on static argument types and does not directly provide lambda's keyword/optional formals; overlapping rest clauses are order-sensitive. | [D50](#source-d50) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | Investigated base generic interfaces (one designated receiver argument) and the separate Swindle overview/author-documentation route. The latter's detailed multi-argument selection/conflict contract was not accessible; no inspected witness yet establishes multiple-runtime-type dispatch. Keep multi-dispatch experiments gated on that provider contract. | [D61](#source-d61), [D73](#source-d73) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | standard_library | User structs implement gen:dict methods for dict-ref and functional dict-set or mutating dict-set!. The documented alist implementation supplies custom lookup/update. Unsupported primitive methods, invalid keys or unsuitable mutability can fail; these are dictionary calls, not native bracket assignment. | [D63](#source-d63) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | interface/class* separates required method names from class implementations and checks nominal implementation. Generic interfaces separately declare receiver operations and struct method tables; membership is not merely any same-named procedure. | [D59](#source-d59), [D60](#source-d60), [D61](#source-d61) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | partial | Experimental Typed Racket Object/Instance types describe field/method types; the independent point-object example satisfies that shape without naming its class. Ordinary racket/class interfaces remain nominal. The typed class feature is explicitly experimental and does not promise backward-compatible typed/untyped interaction. | [D62](#source-d62), [D59](#source-d59) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | The current interface form supports public/override default bodies, added in base 8.17.0.4. Multiple inherited defaults with different origins require an overriding default to resolve the conflict; default bodies cannot invoke super. Older signature-only descriptions must not erase this versioned facility. | [D60](#source-d60) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | Class conformance is declared when building a class, while define-generics defaults can adapt existing values when defining a new abstraction. Neither inspected route supplies old-type plus old-abstraction conformance; Swindle detail access also failed. A wrapper is an alternative, not evidence of retroactive identity-preserving adoption. | [D59](#source-d59), [D61](#source-d61), [D73](#source-d73) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | Base generics use runtime receiver tables; Algebraic Racket supplies explicit lexical instances and minimal-member checks. Its inspected manual explicitly lacks type constraints, so these dictionary-like values do not establish constraint-selected evidence. Revisit only with a concrete constrained resolver/provider, not the word class. | [D61](#source-d61), [D68](#source-d68) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | Class/interface declarations reject conflicting required declarations/default origins unless resolved explicitly, and override forms distinguish replacement from new members. Generic defaults and fallbacks are a separate runtime dispatch mechanism; these rules are not a global theorem covering unrelated #lang extensions. | [D60](#source-d60), [D61](#source-d61), [S4](../profiles/racket.md#source-s4) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | partial | class/c and object/c can check supplied field invariants and method/dependent contracts at runtime; the documented positive-size and subclass counterexamples fail. Internal/external contracts cover different call paths. This checks expressed properties at boundaries, not every algebraic law or a universal proof. | [D66](#source-d66), [S4](../profiles/racket.md#source-s4) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | send-generic checks the class/interface receiver relationship before invoking its runtime method; send dispatches by receiver. Class construction and optional contracts provide distinct checks, not static assurance of arbitrary method bodies. | [S4](../profiles/racket.md#source-s4), [D59](#source-d59) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | Different classes can implement one named interface and clients can use that interface's operations without their concrete class definitions. This is runtime object abstraction, not evidence that representation identity/reflection disappears or that base Racket statically checks an existential package. | [D59](#source-d59), [D60](#source-d60), [D65](#source-d65) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | standard_library | dynamic-require resolves/loads separately declared modules and instantiates them in the current namespace registry; a symbol requests an export. Missing/protected exports and initialization can fail, and shared registries need coordination against concurrent loading. Loading is not sandboxing or ABI validation. | [D70](#source-d70) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | Dynamic modules and actual ffi/unsafe declarations were inspected, alongside the C API overview's distinct CS/BC interfaces. These establish loading/FFI, not an application-versioned stable plugin boundary. Provider negotiation, representation and lifetime compatibility remain unqualified; require a named versioned ABI contract before adoption. | [D70](#source-d70), [S10](../profiles/racket.md#source-s10), [D72](#source-d72) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | standard_library | is-a? tests a value against a class or nominal interface; a successful test allows using the same object through that more specific runtime API. It does not transform layout or introduce a static cast in untyped Racket; unrelated values return #f. | [D65](#source-d65) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | partial | dynamic-rerequire reloads modified source/transitive modules first loaded through it. Redeclarations replace corresponding bindings but inspectors, constants and cross-phase persistence restrict them. Struct re-evaluation creates new types: retained old values/procedures are not migrated, and these APIs do not promise rewriting active stack frames. | [D71](#source-d71), [S1](../profiles/racket.md#source-s1), [D67](#source-d67) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | A class expression takes one superclass and inherits its implementation; object% is the root. Initialization must invoke the superclass protocol. Interfaces may be multiple, but do not make multiple state-bearing superclass slots. | [D59](#source-d59), [S4](../profiles/racket.md#source-s4) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | There is one class superclass, but traits combine implementations with explicit exclusion/renaming and current interfaces can inherit defaults from multiple superinterfaces. Conflicting default origins require explicit override. This is behavior composition, not multiple state-bearing class bases or a general diamond-layout rule. | [S4](../profiles/racket.md#source-s4), [D60](#source-d60) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | define/override requires an inherited method; new public definitions cannot silently replace one. final methods prohibit further replacement and pubment/augment/inner controls cooperative extension. Compatibility beyond method availability can be constrained by class contracts; it is not automatic behavioral-subtyping proof. | [S4](../profiles/racket.md#source-s4), [D66](#source-d66) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | language | mixins are class-producing functions with checked input/output interfaces, and traits provide composable implementations with explicit conflict operations. Applying a mixin creates a subclass; application order and inherited initialization requirements matter, rather than mutating existing objects. | [S4](../profiles/racket.md#source-s4) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | standard_library | racket/surrogate generates a host with a private replaceable delegate and documented forwarding methods; set-surrogate invokes enable/disable hooks. A delegate receives the original receiver and a super-call procedure. Replacement is explicit and callbacks/effects remain user code. | [D64](#source-d64) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | partial | struct #:sealed prevents any further subtype, a closed leaf. For classes, class-seal uses a key and supplied callbacks to control instantiation or new members; callbacks must enforce the policy. Neither is claimed as a statically enumerated permitted-subclass family for all racket/class implementations. | [D14](#source-d14), [D65](#source-d65) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | partial | Typed Racket supplies Listof/Pairof and parameterized struct/define-type declarations. These static parameters belong to the typed dialect, not arbitrary base-Racket values; mutable containers can impose invariant parameters. | [D76](#source-d76), [D77](#source-d77), [D82](#source-d82) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | partial | Typed Racket All and lambda #:forall quantify a function's type variables; the documented list-length works across element types. inst selects type arguments when inference is insufficient; this does not select a distinct machine-code specialization. | [D75](#source-d75), [D82](#source-d82) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | partial | Typed Racket infers local let bindings, constants and loop initializers; function boundaries can require annotations. Higher-order polymorphic arguments can defeat local inference and need inst, so removing an annotation is not universally contract-preserving. | [D78](#source-d78), [D77](#source-d77) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | partial | Separate #lang plait documents HM-style generalized inference across mutually recursive definitions. Value restriction, forbidden recursive types and polymorphic-recursion inference fuel constrain it; this is not a principal-type guarantee for Typed Racket or arbitrary Racket macros. | [D79](#source-d79) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | partial | Typed Racket's documented quantified intersection with Symbol constrains a type variable by a type relation. This is narrower than an operation dictionary or generic-interface constraint system; the guide explicitly excludes its generic interfaces. | [D75](#source-d75), [D77](#source-d77) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | Inspected Typed Racket singleton/refinement types and Cur dependent Pi/data forms. Value-indexed predicates are documented, but a staged compile-time value-parameter binder and evaluation contract were not established. B4/B9 needs a concrete constant-parameter instantiation with rejection/effect rules before equating these mechanisms. | [D75](#source-d75), [D81](#source-d81), [D84](#source-d84) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | partial | Typed Racket function arguments are contravariant and results covariant; mutable Boxof is invariant and inference can widen a singleton initializer. Annotation or inst changes the chosen type, not the mutability obligation. | [D76](#source-d76), [D77](#source-d77) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | partial | Typed Racket's optional optimizer specializes selected numeric/list/vector operations using known types. Explicit inst chooses static arguments but does not promise cloning generic code. Disabled optimization and Optional mode remove optimizer assumptions; neither speed nor code-size savings is universal. | [D80](#source-d80), [D82](#source-d82) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | partial | Typed Racket's experimental define-new-subtype creates a fresh static subtype even when representation is unchanged. Runtime predicates cannot distinguish it; this is a typed identity mechanism, not a new runtime tag or a base-Racket static check. | [D81](#source-d81) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | Typed Racket Object types accept independently constructed objects with compatible members; its documented point example is structural. The class/type subsystem is experimental, and this does not make ordinary nominal struct identities structural. | [D62](#source-d62) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | partial | Typed Racket U combines types directly; its conditional example yields a union of String and a symbol singleton without an explicit sum declaration. Runtime representation and boundary checks remain those of the selected members and checking mode. | [D75](#source-d75), [S18](../profiles/racket.md#source-s18) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | partial | Typed Racket intersection combines simultaneous types; the quantified Symbol intersection is an explicit witness. Function case-> is ordered and excludes dependent arrows, so overloaded function intersections do not erase their call-domain restrictions. | [D75](#source-d75) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | partial | Typed Racket can distinguish False from a present value in a union and narrow it with guards. This chooses #f as an absence convention, not Java null; a legitimate false payload needs another representation to avoid ambiguity. | [D75](#source-d75), [S12](../profiles/racket.md#source-s12) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | partial | Occurrence typing uses predicate propositions and immutable-field/let aliases to narrow paths. Mutation and REPL variables restrict refinement; a runtime assert can fail rather than establish an unconditional static fact. | [S12](../profiles/racket.md#source-s12) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | partial | Deep Typed Racket uses boundary contracts; Shallow checks local shapes, while Optional omits runtime type checks. Higher-order crossings can add wrappers and cost, and unsupported contract generation can reject a boundary. These modes are not interchangeable soundness promises. | [S18](../profiles/racket.md#source-s18), [D77](#source-d77) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | partial | Experimental Typed Racket Class rows have an explicit All row binder and row-inst. The documented identity preserves an imported field row. Row is not an ordinary type, and the Class form accepts one row variable; this does not qualify every record/variant operation. | [D62](#source-d62), [D82](#source-d82) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | partial | require/typed #:opaque exposes a provider-predicate-defined abstract type across a module boundary. This is a documented opaque-type construction, not a trait-associated projection or proof that implementations obey all abstract laws; the predicate/provider remains trusted at that boundary. | [S18](../profiles/racket.md#source-s18), [D82](#source-d82) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | partial | The separate Cur language provides indexed inductive equality: PM-refl returns equality with the same value in both index positions, and elimination transports that equality. This is an indexed-constructor witness, not a GADT guarantee for ordinary Racket structs; some manual example forms fail. | [D85](#source-d85), [D83](#source-d83) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | partial | Cur's documented lambda accepts a Pi-typed type constructor and applies it to a universe type. This is explicit type-level abstraction in cur-lib's checked core, not inference of higher-kinded arguments by base Racket or Typed Racket. | [D84](#source-d84), [D83](#source-d83) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | unknown | Typed Racket All/inst and its higher-order inference caveats were inspected, alongside Cur's quantified type-function example. No checked witness retaining a polymorphic term function inside an argument/container was established. B3/B4 should inspect a nested-quantifier example and boundary contract before relying on higher rank. | [D75](#source-d75), [D77](#source-d77), [D84](#source-d84) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | partial | Experimental Typed Racket dependent arrows can relate arguments/results through named dependencies and restricted propositions. The safe-ref example checks an index against vector length. Dependencies must be acyclic; this is not arbitrary executable type computation or base-language dependent typing. | [D81](#source-d81) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | partial | Typed Racket's experimental Refine supports restricted logical propositions, including linear integer arithmetic and selected access paths. Enabling refinements permits the documented checked index example; arbitrary predicates require distinct treatment and do not become general solver proofs. | [D81](#source-d81) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | partial | Typed Racket define-type supports parameterized and productive recursive type definitions; nonproductive recursive aliases are rejected. This computes type structure through the declared constructor/alias mechanism, not arbitrary runtime evaluation or a general termination guarantee. | [D82](#source-d82) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | Inspected Typed Racket's ordinary type/mutation contracts and Turnstile's type-system/catalog routes. Catalogued linear examples are not enough: upstream lin.rkt and lin+chan.rkt bodies were unavailable. B3/B6 must inspect a pinned exactly-once checker with both drop and duplication rejection before qualification. | [D77](#source-d77), [D93](#source-d93), [D94](#source-d94) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | partial | Cur checks generated terms in its documented Curnel boundary; phase-1 Racket macros may generate them but are not thereby proofs. cur-axiom adds trusted assumptions. This qualifies an explicit proof-language route, not arbitrary base-Racket effects, FFI or every package. | [D83](#source-d83), [D84](#source-d84) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | partial | Rosette's documented assert-on-fuel finitization can show a bound sufficient for all modeled inputs when verification returns unsat. An assume-on-fuel policy instead excludes executions. This is bounded modeled termination evidence, not a universal totality checker; solver/domain and expansion costs remain. | [D10](#source-d10) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | Typed Racket's type/contract route and Turnstile's channel-example catalog were investigated. Payload types and file names do not establish a checked communication-state transition system; the example bodies were unavailable. B5/B6 needs a pinned protocol witness, invalid-order rejection and cancellation/endpoint ownership contract. | [D75](#source-d75), [D93](#source-d93), [D94](#source-d94) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | module and #lang define named units with require/provide; the initial language supplies the body syntax. Declaration is distinct from instantiation, whose body can perform effects. This scope is racket/racket/base, not every #lang's source grammar. | [D86](#source-d86) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Module definitions are private unless provided; provide supports explicit selection and renaming. This controls normal client bindings, not a blanket sandbox against every reflective or privileged operation. | [D88](#source-d88) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | require can prefix, rename, select or exclude imported bindings to resolve collisions. Two conflicting imports inside one module are not silently last-wins; the top-level REPL has different replacement behavior. | [D87](#source-d87) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | standard_library | Racket modules support separate compilation, while racket/unit permits separately compiled implementations connected through separately declared signatures. Link/interface compatibility does not prove user laws or prevent initialization effects. | [D92](#source-d92), [D89](#source-d89) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | standard_library | racket/unit supplies first-class units with signature imports and exports; compound-unit binds concrete implementations to those imports before invocation. Construction/link checking is separate from executing bodies, and missing/incompatible exports produce errors. | [D90](#source-d90), [D91](#source-d91) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | partial | Base modules prohibit mutual dependency; units support mutually dependent separately compiled fragments. compound-unit invokes in linking order and checks init-depend constraints, so a cycle is not permission to read an uninitialized imported binding. | [D92](#source-d92), [D91](#source-d91), [D90](#source-d90) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | standard_library | define-signature can reside in a separate module, as the toy-factory^ construction demonstrates, independently of importing/exporting unit implementations. Optional signature contracts guard the relevant boundaries, not internal uses or arbitrary semantic laws. | [D89](#source-d89), [D90](#source-d90) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | Typed Racket occurrence checks and the Turnstile linear-example catalog were investigated, but the catalog's fixed source could not be retrieved. Static at-most-once checking is unqualified, not absent; inspect that dialect's consumption rules before choosing an ownership baseline. | [S12](../profiles/racket.md#source-s12), [D93](#source-d93) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | unknown | Ordinary bindings can alias the same object. The Turnstile linear-example route did not yield inspectable transfer/invalidation rules; neither immutable values nor GC establishes moves. Reopen on a concrete dialect rule and rejected use-after-transfer witness. | [S1](../profiles/racket.md#source-s1), [D93](#source-d93) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | unknown | Typed refinements and semaphore scope were inspected, but neither establishes a temporary shared-read lease with expiry/escape checks. Turnstile's catalog alone cannot fill the gap; inspect an actual shared-borrow construction before relying on alias lifetime restrictions. | [S12](../profiles/racket.md#source-s12), [D103](#source-d103), [D93](#source-d93) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | partial | call-with-semaphore provides a cooperative dynamic exclusive-access region and releases on escape; its continuation barrier restricts re-entry. It is not a borrow type: unguarded aliases can still mutate, so exclusion requires every competing access to use the same semaphore. | [D103](#source-d103) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | language | The managed evaluation model retains reachable objects, so a live safe reference keeps its referent available without explicit lifetime parameters. This does not protect raw FFI addresses after free or missing foreign roots; BC embedding requires explicit collector registration. | [S1](../profiles/racket.md#source-s1), [D110](#source-d110) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | Custodians group shutdown resources and foreign allocations have individual free/finalizer protocols, but these inspected routes do not establish a scoped allocation arena. Do not infer arena reclamation from killing custodial threads; next inspect a concrete allocator registering every allocation with bulk release. | [D98](#source-d98), [D95](#source-d95), [D96](#source-d96) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Binding/passing a compound value copies an object reference, not its contents: the Reference's x/y vector example observes mutation through either alias. Immutable containers constrain mutation, not sharing; no universal implicit deep copy or ownership-consuming assignment follows. | [S1](../profiles/racket.md#source-s1) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | standard_library | A caller can pass a mutable box and the callee use set-box!; immutable boxes reject mutation. FFI _ptr modes additionally describe allocated input/output conversions. These are aliased mutable containers or explicit conversion protocols, not copyback into a caller's lexical variable. | [D99](#source-d99), [S10](../profiles/racket.md#source-s10) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Typed Racket occurrence typing refuses refinements of mutated bindings and mutable-field paths, qualifying which facts remain safe through aliases. This is not unique ownership: base bindings still share mutable objects. No general prohibition on two simultaneous references is claimed. | [S12](../profiles/racket.md#source-s12), [S1](../profiles/racket.md#source-s1) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | partial | call-with-input-file* and call-with-output-file* close the acquired port when control leaves their dynamic extent, including continuation/prompt escapes. This is scoped library destruction, not a destructor attached to every value; ordinary reachability loss does not automatically close output ports. | [D58](#source-d58) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | standard_library | dynamic-wind registers a post-thunk around a body, running it when that dynamic extent is exited. Continuation re-entry can run pre/post again; this is a dynamic-wind protocol, not an exactly-once lexical defer stack. | [D4](#source-d4) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | standard_library | dynamic-wind supplies before/body/after cleanup around normal completion and control escape, and the starred file combinators close across dynamic exit. Cleanup code itself can escape; process termination and unbounded blocking are not covered by a universal finally guarantee. | [D4](#source-d4), [D58](#source-d58) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | standard_library | Starred call-with-file combinators pair open/close across dynamic exit. Custodians additionally close registered OS resources and stop managed threads, but do not turn arbitrary user objects into deterministic destructors. Foreign finalization remains a separate lifetime mechanism. | [D58](#source-d58), [D98](#source-d98), [D96](#source-d96) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | partial | dynamic-wind's documented post-thunk can redirect an in-progress continuation transfer; the cancel-canceled example demonstrates replacement rather than automatic failure aggregation. Cleanup can itself raise/escape. This is a control-transfer contract, not a universal suppressed-exception ordering policy. | [D4](#source-d4) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | dynamic-wind post-thunks and custodial foreign shutdown were inspected: the latter runs atomically, while neither supplies an inspected suspendable cleanup task with completion/cancellation supervision. Keep asynchronous teardown unqualified until a concrete provider documents await, cancellation masking and failure precedence. | [D4](#source-d4), [D96](#source-d96), [D102](#source-d102) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | Breaks are disabled on entry to dynamic-wind pre/post thunks unless cleanup explicitly re-enables them; disabled breaks can be queued for later delivery. This default masking does not protect against arbitrary thread/process termination, and custodian shutdown/kill-thread must not be generalized to running every user's after-thunk. | [D97](#source-d97), [D102](#source-d102), [D98](#source-d98) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | platform_api | The documented managed reachability model permits collection of inaccessible objects; the BC 3m interface explicitly traces registered pointers and repairs moved references. Runtime implementation scope is separate from the FFI's raw allocations and manual release obligations. | [S1](../profiles/racket.md#source-s1), [D110](#source-d110) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | platform_api | BC's C embedding API scheme_dont_gc_ptr/scheme_gc_ptr_ok explicitly reference-counts protection from collection; registrations must balance. This is foreign-root retention, not automatic reference counting of Racket bindings, and on 3m it does not stop movement. | [D110](#source-d110) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | platform_api | Reachability, not incoming-reference count, determines managed garbage; wills explicitly describe jointly unreachable objects and cycles becoming ready. Thus managed strong cycles can become reclaimable. Foreign raw memory and self-reachable late-finalizer objects have different rules, and no collection deadline is implied. | [S1](../profiles/racket.md#source-s1), [D105](#source-d105), [D95](#source-d95) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | standard_library | make-weak-box does not retain its value; weak-box-value returns the live value or a fallback after clearing. Immediate/permanently reachable values need not clear, and observation supplies neither a cleanup deadline nor an ownership claim. | [D104](#source-d104), [S1](../profiles/racket.md#source-s1) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | standard_library | Wills become ready after unreachability and run through an executor; callbacks can make values reachable again. FFI register-finalizer uses late wills, cannot safely capture its target, has alias/double-free hazards and is not guaranteed at place exit. Timing is nondeterministic. | [D105](#source-d105), [D95](#source-d95) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | standard_library | collect-garbage distinguishes major/minor/incremental requests; incremental requests may expire, increase memory, or lengthen minor collections. Custodian memory limits are checked with collector/accounting constraints and can overshoot during large allocation; neither mechanism guarantees a hard real-time pause or byte ceiling. | [D101](#source-d101), [D98](#source-d98) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | standard_library | FFI atomic-interior/interior allocations can be immobile while retained. malloc-immobile-cell gives a stable manually freed cell containing a managed value, not a promise that the contained value is immobile. BC reference-counted roots keep values alive but do not pin 3m objects. | [D95](#source-d95), [D110](#source-d110) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | standard_library | ffi/unsafe exposes cpointers, pointer arithmetic, ptr-ref/ptr-set!, raw malloc/free and unchecked foreign declarations. Correct allocation origin, element type, bounds and lifetime are caller obligations; freeing collector-managed allocation modes is invalid. | [D95](#source-d95), [S10](../profiles/racket.md#source-s10) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | standard_library | define-cstruct describes C storage with alignment and field #:offset controls, not a Racket list masquerading as a struct. The declared layout must match the target ABI; padding/alignment declarations do not prove a valid backing allocation or retained lifetime. | [D107](#source-d107) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | standard_library | _fun/_cprocedure build ABI-qualified foreign callouts from declared C types; declarations do not verify the C signature. CS blocking callouts permit collection and therefore need immobile managed arguments. errno capture, varargs conventions and original-place restrictions require explicit selection. | [D106](#source-d106), [S10](../profiles/racket.md#source-s10) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | standard_library | FFI converts closures to C callbacks; #:keep controls retention and foreign-held callbacks must remain reachable until foreign use ends. CS callbacks are atomic; blocking/escaping is restricted, async-apply has exactly-once thunk obligations, and callback exceptions require the documented callout opt-in. | [D106](#source-d106) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | FFI callouts and backend-dependent vm-primitive/vm-eval were inspected; neither is an inspected inline-assembly form with register/clobber constraints. A primary-manual search produced no such witness. Inspect a specific assembler/compiler extension before assigning support; foreign machine code is not inline assembly. | [S10](../profiles/racket.md#source-s10), [D111](#source-d111) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | box-cas! compares by eq? and may fail spuriously; callers must account for retry. The memory-order chapter separately provides acquire/release fences for weakly ordered parallel execution. Atomic FFI allocation is unrelated to atomic synchronization, and no blanket sequential consistency is inferred. | [D99](#source-d99), [D100](#source-d100) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | Raw pointer access and machine acquire/release ordering were inspected, but neither establishes observable MMIO/volatile device transactions or access-width guarantees. These are separate from synchronization. Reopen on a target-specific device accessor and compiler contract, not on ffi/unsafe availability alone. | [D95](#source-d95), [D100](#source-d100) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | raco exe/compiler/embed bundles Racket runtime and modules, while Inside documents embedding that runtime into a host. Neither inspected route demonstrates execution without a hosted OS or full required runtime. Next inspect an actual reduced-runtime/bare-metal target and its supported subset. | [D108](#source-d108), [D109](#source-d109) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | standard_library | ffi/unsafe and vm-primitive visibly identify operations outside ordinary safety; raw pointer/type/retention mistakes can corrupt the process. The boundary is an explicit unsafe library interface, not a proof that a wrapper or all native callbacks obey its obligations. | [S10](../profiles/racket.md#source-s10), [D111](#source-d111), [D95](#source-d95) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | third_party | Rebellion's present/absent variants and option-case distinguish missing from a present #f; option/c checks payloads at a contracted runtime boundary. This is an external dynamically checked representation, not a base-Racket static sum or mandatory exhaustive match. | [D113](#source-d113) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | third_party | Rebellion success/failure wrap separate alternatives; result/c constrains success and failure payloads. result wraps a body's returned value or raised error, and result-case dispatches handlers. Runtime contracts and explicit inspection do not force every caller to handle failure. | [D114](#source-d114) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | raise transfers any value to the dynamic exception handler; primitives normally raise exn structures. with-handlers selects a matching predicate after escaping to its handler context. call-with-exception-handler instead runs in the raise continuation, normally protected by a barrier; returning forwards the exception, not a recovery value. | [D112](#source-d112) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | unknown | Inspected Typed Racket arrow/type grammar and Racket's dynamic exception protocol, but neither establishes checked propagated exception families. Effect Racket's runtime effect contracts are a different mechanism. Do not infer static throws coverage; inspect a concrete typed exception extension when a checked-error consumer needs it. | [D75](#source-d75), [D112](#source-d112), [D115](#source-d115) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | unknown | Rebellion result/result-case and option-flat-map were inspected: exception wrapping and absence forwarding are documented, but no inspected Result bind/try-style construction forwards the typed failure alternative. Explicit branching remains the baseline; next inspect a provider's actual failure-short-circuit implementation. | [D113](#source-d113), [D114](#source-d114) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | standard_library | exit invokes a replaceable exit-handler, whereas ordinary exceptions use exception handlers. The default executable exit handler flushes the original plumber and terminates the OS process; an override may return. This distinguishes default termination from recoverable errors without claiming an unconditional panic primitive or universal finally cleanup. | [D121](#source-d121), [D112](#source-d112) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | The exception protocol can transfer control and Effect Racket supplies resumptions, but these inspected witnesses do not show a failure site publishing named recovery choices selected by its handler. Targeted primary-manual search added no concrete restart construction. Reopen on such a library/witness; generic continuation expressibility is not recovery support. | [D112](#source-d112), [D115](#source-d115) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | Inspected exn message/continuation-mark fields and Rebellion failure-error payloads; neither establishes an automatic structured causal-chain API or an inspected cause-preserving wrapper. Stack context is not cause identity. Next inspect a named exception subtype/provider with wrapping and traversal semantics for LOG diagnostics. | [D112](#source-d112), [D114](#source-d114) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | standard_library | racket/contract checks inputs and outputs at protected boundaries; ->i can relate result predicates to argument values, as in the documented real-sqrt/account examples. Blame is dynamic, checking has runtime cost, and unprotected internal calls are not thereby verified. | [S2](../profiles/racket.md#source-s2), [D116](#source-d116) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | standard_library | contract-out can attach predicates to exported values, and dependent account-operation contracts express state/result relationships at crossings. These are checked boundary invariants, not continuously checked heap properties or proof that all internal mutation preserves them; aliases and unprotected access need their own discipline. | [S2](../profiles/racket.md#source-s2), [D116](#source-d116) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | Unreleased Effect Racket's ->e checks performed effects and resumption values at runtime; it is an effect contract, not static effect-row inference. Coverage requires cooperating operations/dialect code; higher-order imports across its language boundary are sealed. | [D115](#source-d115) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | Effect Racket's parameterized runtime contracts/handlers and Typed Racket's All/function types were inspected, but no concrete abstraction preserving a caller's checked effect set was established. Dynamic handler forwarding is weaker than effect-set polymorphism. Next inspect a typed provider with an actual higher-order rejection witness. | [D115](#source-d115), [D75](#source-d75) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | partial | Effect Racket declares operations and handles them with deep continue or shallow continue*; the store and multi-shot amb examples provide concrete resumption semantics. Package explicitly unreleased, with restricted dialect interoperation; this is not base-Racket syntax or a production compatibility promise. | [D115](#source-d115) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | Security guards check initial file/network access; the resulting port remains usable after guard changes until closed or shut down. Possession of that port conveys access, while the initial guard retains host ambient permissions. Sandbox-returned impersonators/structures can execute behavior, so sandboxing is not complete OS isolation. | [D117](#source-d117), [S7](../profiles/racket.md#source-s7) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | partial | Effect Racket demonstrates pure/c as ->e none/c any/c, rejecting an effectful callback's write operation. Enforcement is dynamic and limited to its cooperating effect boundary; no base-Racket purity theorem or arbitrary foreign-code coverage is inferred. | [D115](#source-d115) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | Security guards/sandbox access restrictions and Effect Racket operation contracts were inspected, but neither supplies a sensitive-label propagation/noninterference witness. Authority restriction is not taint tracking. Next inspect a specific IFC dialect with implicit-flow and declassification examples before using this as a secrecy guarantee. | [D117](#source-d117), [S7](../profiles/racket.md#source-s7), [D115](#source-d115) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | Rosette verify searches for assertion counterexamples under explicit assumptions; the bitvector midpoint example distinguishes testing from modeled verification. Trust includes symbolic translation and solver, with supported-language and finitization/bitwidth limits. Unsatisfiable queries do not establish unrestricted Racket/FFI correctness. | [D10](#source-d10) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | partial | delay/thread starts asynchronous computation and force waits for its result; sync waits on completion events while other Racket threads run. This is a source-level library suspension mechanism, not an async/await function-color contract; scheduling and OS-thread usage are backend-specific. | [D118](#source-d118), [D119](#source-d119) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | racket/promise supplies delay/force and delay/thread; values or exceptions are cached, and force waits for the computing thread. A delay/thread whose thread terminates without a result raises on force. Ordinary delay is demand-driven, so a promise does not by itself imply background execution. | [D118](#source-d118) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | call-in-nested-thread blocks its caller until the nested thunk completes and forwards its exception; nested calls also define waiting and break-transfer behavior. This is a single nested-thread scope, not automatic joining of every detached thread created inside it, nor guaranteed prompt termination when breaks are disabled. | [D102](#source-d102) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | standard_library | break-thread requests asynchronous exn:break delivery when enabled; disabled breaks remain pending and delivery timing is otherwise unbounded. kill-thread is a different termination operation. dynamic-wind transitions mask breaks by default, but a pre/post thunk may explicitly re-enable them; cancellation must not promise arbitrary cleanup. | [D97](#source-d97), [D102](#source-d102) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | standard_library | sync/timeout limits waiting and returns #f or invokes a polling fallback; the documented worker may continue after timeout. alarm-evt accepts wall-clock or monotonic milliseconds (monotonic option since 8.3.0.9). Neither operation is an execution kill switch or hard real-time bound. | [D119](#source-d119) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | standard_library | parameterize creates fresh thread cells; new threads inherit parameter values and captured continuations carry parameterization across threads. Direct parameter updates affect the current thread's cell. Values themselves can be mutable shared objects, so context conveyance is not deep isolation. | [D120](#source-d120) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | standard_library | Racket continuations capture control frames to a prompt and restore them with dynamic-wind transitions; coroutine threads also suspend/resume computations. Continuation barriers and prompt availability constrain transfer. This preserves control state, not a deep snapshot of referenced objects or a promised fixed native-stack layout. | [D4](#source-d4), [D102](#source-d102) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | standard_library | make-async-channel with a positive item limit makes puts block when full and gets block when empty; #f is unbounded. Capacity counts items rather than bytes, and successful enqueue does not acknowledge downstream processing or durable commit. Abandonment requires a separate shutdown protocol. | [D56](#source-d56) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | Racket thread shares process objects. The newer #:pool path (added base 8.18.0.2) supports parallel threads on CS; BC and ordinary coroutine scheduling have different parallelism limits. Shared memory does not imply atomic compound updates or race freedom. | [D102](#source-d102) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | racket/async-channel exchanges values between independently running threads; a positive capacity bounds the queue and blocks puts when full, while #f is unbounded. Sending a mutable object shares that object rather than creating an isolation boundary. | [D56](#source-d56) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | third_party | actor-lib supplies define-actor state machines: queued method handlers run serially and return next state plus result. The counter construction is concrete. Handler failures and suspend-to-kill behavior matter; arbitrary mutable aliases retained or returned by handlers are not deep-isolated. | [D123](#source-d123) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | partial | Places separate Racket VMs and restrict/copy messages, isolating ordinary mutable object graphs between places. Explicit shared byte/fixnum/flonum arrays and foreign facilities are exceptions; thread-simulated fallback and host resources require separate qualification. This is not universal thread isolation. | [D122](#source-d122) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | Semaphores provide wait/post and synchronizable peek events; call-with-semaphore releases on escape from its dynamic extent. Mutual exclusion depends on every conflicting access using the same semaphore; neither the primitive nor its wakeup protocol validates application invariants. | [D103](#source-d103) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | partial | For communication restricted to copied/immutable ordinary place messages, separate VMs prevent cross-place mutable-object sharing rather than merely detecting observed races. Exclude explicit shared arrays, foreign access and races within each place. No whole-language static race checker is established. | [D122](#source-d122) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | partial | Goblins supplies composed transactional actor-state updates: bcom changes and actormap-turn results can be discarded or merged. Its failure example distinguishes these from set! mutations. This is an external in-memory actor-state mechanism, not established general shared-memory conflict-retry STM or rollback of I/O. | [D125](#source-d125) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | standard_library | for/async creates a future for each iteration and touches results; completion/touch order is not sequential effect order. Future-safe operations can run concurrently, while unsupported operations and CS/BC behavior restrict execution. Fan-out, allocations and speedup remain workload-dependent. | [D126](#source-d126) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | standard_library | distributed-places-lib connects nodes through TCP/message routers and SSH launch; configuration requires matching Racket versions. Remote death can invoke configured restart handling. These explicit lifecycle mechanisms do not establish durable delivery or exactly-once application effects. | [D124](#source-d124) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | standard_library | Distributed places supplies supervise-place-at and restart-on-exit configuration for monitored places/nodes, including custom restart procedures/restarter objects. This is a named component-lifecycle mechanism, not a claim that all Racket threads form an Erlang-style supervision hierarchy. | [D124](#source-d124) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | standard_library | The distributed-places restarter exposes retry count, delay and on-final-fail; its failure history resets after survival for twice the configured seconds. node-send-exit requests immediate shutdown. Application-specific escalation and graceful resource cleanup are not inferred. | [D124](#source-d124) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | unknown | Inspected remote restart and Goblins snapshot/restore mechanisms do not establish a process-durable workflow history. Serialization describes values, not a crash-atomic workflow commit protocol. Next inspect a named persistence/recovery implementation and its crash window before using this for durable work. | [D124](#source-d124), [D125](#source-d125), [D127](#source-d127) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | unknown | Goblins in-memory snapshots and distributed-place restart were inspected; neither supplied a recorded external-history replay/versioning contract. Next require the event log, nondeterminism interception and code-version compatibility rules. Restoring actor state alone must not qualify deterministic replay. | [D125](#source-d125), [D124](#source-d124) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | unknown | actor-lib serialized dispatch and distributed-place restart do not establish durable repeated-operation identity. No inspected deduplication table/retention protocol supports that stronger claim. Next inspect a concrete operation-ID implementation and crash-between-effect-and-ack behavior; retries may repeat effects. | [D123](#source-d123), [D124](#source-d124) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | standard_library | serializable-struct/versions supplies old-version deserializers, with a concrete point migration adding a coordinate and separate cyclic reconstruction. This transforms serialized data, not live continuation frames. Export contracts do not automatically protect deserialization; use the documented guard boundary. | [D127](#source-d127) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | Distributed restart policies and Goblins transactional restoration were checked but provide no stated fault-state set with closure and convergence evidence. Next require a concrete algorithm and proof/model for that fault set. Retry or rollback success is not a self-stabilization argument. | [D124](#source-d124), [D125](#source-d125) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | partial | raco make detects stale compiled artifacts through source/dependency timestamp and hash rules and rebuilds from source. This is a concrete narrow development-tool reconciliation mechanism, not arbitrary running-state repair or detection of every corrupted cache artifact. | [D133](#source-d133) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | begin-for-syntax and phase-specific imports run helper computations during expansion; the documented wrong-phase binding failure demonstrates the boundary. This is phase execution, not a promise that arbitrary expressions are pure, terminating or folded into runtime constants. | [S3](../profiles/racket.md#source-s3) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | constructible | The inspected #reader five.rkt construction consumes characters with read/read-syntax and returns a replacement form before ordinary expansion. It witnesses programmable reader substitution, not a built-in C-style textual preprocessor; reader code itself executes with the chosen host authority. | [D131](#source-d131) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | language | syntax-rules pattern/template expansion preserves lexical binding distinctions, as the swap temporary/capture example demonstrates. Deliberate syntax manipulation can choose other binding contexts; hygiene is not an effect or authority restriction on transformers. | [D69](#source-d69) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | language | define-syntax transformers can use syntax-case plus arbitrary expressions to inspect and generate syntax. Helper imports and definitions must exist at the expansion phase. Transformer execution is not automatically pure, bounded or sandboxed. | [D128](#source-d128), [S3](../profiles/racket.md#source-s3) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | standard_library | serializable-struct generates serialization/deserialization information from a field declaration; /versions additionally specifies migration constructors. This is a concrete derived implementation, not automatic derivation of every protocol or behavioral law. | [D127](#source-d127) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | language | Syntax objects carry lexical binding context into later expansion; phase imports separate transformer helpers from runtime code, and compile-syntax subsequently compiles syntax. Binding-carrying code is not a statically typed code value, nor does constructing syntax alone certify every identifier or effect. | [D129](#source-d129), [S3](../profiles/racket.md#source-s3), [D135](#source-d135) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | standard_library | Sandbox evaluator creation/expansion and subsequent evaluation can be subjected to time and memory limits. Accounting/GC can permit memory overshoot, and per-evaluation limits differ from whole-sandbox limits. This bounds the selected sandbox path, not every raco build or arbitrary native extension. | [S7](../profiles/racket.md#source-s7) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | standard_library | racket/sandbox uses security guards and configured file/network permissions, including executable-file access, for sandboxed evaluation/expansion. Supplied host capabilities and returned values require care; this is not an OS security boundary or an automatic restriction on unsandboxed build hooks. | [S7](../profiles/racket.md#source-s7) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | third_party | version-case-lib selects expansion forms using version predicates, including conditional require/declarations. Its documented Racket 6+ use and for-syntax import caveat apply. This external package is not a universal target-feature preprocessor. | [D132](#source-d132) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | standard_library | Object/class/interface utilities inspect object classes, fields and method names subject to inspector control. class-info accessors do not imply unrestricted private-field visibility; opaque structure and class-inspector boundaries remain meaningful. | [D65](#source-d65) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | standard_library | syntax-property attaches structured data to syntax for expanders/tools. Preserved properties survive syntax marshalling whereas others may be discarded, and macro-origin merging has defined behavior. These are syntax annotations, not mandatory runtime object metadata. | [D130](#source-d130) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | standard_library | eval compiles/evaluates supplied code relative to a namespace; eval-syntax preserves the supplied syntax context differently. Ordinary eval retains host authority. racket/sandbox adds explicit resource/security policy but requires careful capability and returned-value handling. | [D135](#source-d135), [S7](../profiles/racket.md#source-s7) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | standard_library | dynamic-send accepts a runtime symbol naming an existing public method; missing method or unsuitable receiver raises an error. This qualifies dynamic member selection, not arbitrary mutation of a class layout or automatic access to private members. | [D136](#source-d136) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | standard_library | serializable-struct and explicit serialization properties define field/vector shape and deserialization information. serialize rejects unsupported reachable content and has cycle restrictions. This is an explicit Racket serialization contract, not inferred interoperability with arbitrary foreign schemas. | [D127](#source-d127) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | partial | continuation-mark-set->context exposes an approximate stack trace expressly unsuitable as reliable programmatic information. Compilation may inline away context unless preservation is enabled. It is diagnostic evidence, not a complete frame/local-variable or security-stack oracle. | [D134](#source-d134), [D135](#source-d135) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | third_party | The external #lang pie language supplies TODO holes. Its checker records serialized context and expected type for editor feedback, with a concrete TODO implementation inspected. This is not a base-Racket/Typed-Racket guarantee that incomplete programs execute usefully through every hole. | [D137](#source-d137), [D138](#source-d138) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Racket file ports and filesystem procedures open, copy, rename, delete and enumerate under host permissions. Security guards check primitive access and parent guards; the initial guard adds no restriction, and an already granted port remains usable after guard changes. | [D139](#source-d139), [D117](#source-d117) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | subprocess starts a child with selected environment/directory and provides wait, status and kill operations. Spawn/exit failure reporting and interrupt/process-group behavior vary by OS; neither losing the handle nor closing ports establishes whole-process-tree termination. | [D141](#source-d141) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | Distribution TCP and UDP libraries provide listeners, connections and datagram sockets, subject to network guards and OS errors. TCP ports are streams; UDP receives preserve one datagram but discard bytes exceeding the supplied buffer. | [D146](#source-d146), [D147](#source-d147), [D117](#source-d117) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | partial | Distribution web-server handles serving; separate http-easy supplies a session client. Limits, TLS and cleanup differ by component. | [D151](#source-d151), [D152](#source-d152), [D155](#source-d155) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | standard_library | json reads/writes jsexprs containing exact integers, finite inexact reals, lists and symbol-keyed objects. read-json reads one value, leaves trailing input, and raises read errors for malformed input; invalid surrogate replacement is optional, not the default. Schema and size validation remain separate. | [D156](#source-d156) |
| [F30.database](../detail-features/f30.md#f30database) Database access | standard_library | db supplies a common connection/query interface with PostgreSQL/MySQL/Cassandra wire clients and SQLite/ODBC native backends. A connection API does not install an engine, ODBC driver or native library; availability, SQL types and failures remain backend-specific. | [D166](#source-d166), [D167](#source-d167) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | Wall-clock seconds/milliseconds and local/UTC calendar conversion differ from current-inexact-monotonic-milliseconds. The latter has a process-relative arbitrary origin; wall-clock changes, calendar zone rules and elapsed durations are not interchangeable. | [D168](#source-d168) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | standard_library | random uses a seedable MRG32k3a pseudorandom generator with explicit state; repeatable simulation state is distinct from racket/random crypto-random-bytes, which draws from an operating-system cryptographic source. | [D44](#source-d44) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | third_party | crypto-lib dispatches through explicitly selected native factories; its 2.0 contract requires OpenSSL >=3.0 for libcrypto. Cipher, AEAD and key operations are concrete, but provider availability/version, nonce/key policy and certification require separate qualification; unavailable algorithms fail. | [D171](#source-d171), [D172](#source-d172) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | partial | The separate config package loads unevaluated parameter data, expands environment/path values and rejects missing #:required parameters. This establishes presence checks, not general field-type or cross-field schema validation; arbitrary application configuration must not be assumed typed. | [D174](#source-d174) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | standard_library | log-message emits level/message/data/topic records to filtered receivers; sync receives a four-field immutable vector. Convenience logging can attach continuation marks. Output handlers, queue/resource bounds, redaction and durable audit delivery are separate concerns. | [D175](#source-d175) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | standard_library | racket/serialize encodes supported graphs to readable trees and deserialize reconstructs graph structure/mutability. Unsupported compound contents fail; only certain cycles work. Format versions and serializable-struct/versions permit explicit migration, not automatic compatibility for arbitrary changed modules or untrusted deserializers. | [D127](#source-d127) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | standard_library | Ports expose block/line/unbuffered modes and explicit flush/close. read-bytes-avail! and write-bytes-avail report partial progress; nonblocking variants may make none. An error can follow partial effects, and flushing a port is not a filesystem crash-durability contract. | [D142](#source-d142), [D143](#source-d143), [D144](#source-d144) |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | standard_library | build-path and simplify-path use Unix/Windows conventions; lexical simplification with filesystem access disabled is not a traversal-security check. Filesystem-aware simplification can raise on cycles yet does not prove every resulting path cycle-free or race-free. | [D140](#source-d140) |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | partial | directory-list sorts paths; fold-files traverses with callback-controlled recursion and follows links by default, optionally reporting links instead. The inspected contract does not establish complete cycle detection or a recoverable permission-error policy for every walk; those remain application preconditions. | [D139](#source-d139) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | standard_library | make-temporary-file creates the resource, avoiding name-collision races; #:base-dir selects placement. Cleanup is explicit; uniform cross-OS private permissions remain unqualified. | [D139](#source-d139) |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | partial | call-with-atomic-output-file stages in the destination directory and cleans its temporary on an escaping exception. Replacement is atomic on Unix/macOS, but the documented Windows replacement fallback can involve multiple renames. No cross-filesystem atomicity or crash-durability guarantee follows. | [D139](#source-d139) |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | standard_library | filesystem-change-evt is one-shot and stays ready. OS granularity can overreport; unsupported monitoring fails. Re-arm and rescan rather than assume a lossless journal. | [D139](#source-d139) |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | partial | racket/cmdline command-line parses option groups, positional #:args and usage failures/help. The inspected grammar supports handlers, but no integrated subcommand-routing contract was established; a documented higher-level dispatcher would be needed before crediting that additional policy. | [D145](#source-d145) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | standard_library | subprocess can create stdin/stdout/stderr pipes or merge stderr; returned ports must be closed. Finite OS pipe buffers can deadlock serial write/read/wait patterns. Custodian registration is optional and OS/process-group kill behavior does not ensure descendant cleanup. | [D141](#source-d141) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | standard_library | tcp-listen/accept/connect create stream ports; hostname connection attempts can try multiple addresses. Reads/writes follow partial port contracts, and both connection ports require closure; listener closure does not close accepted connections. Separate deadline/cancellation policy is needed around blocking work. | [D146](#source-d146), [D143](#source-d143), [D144](#source-d144) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | standard_library | udp-receive! consumes one datagram and returns count plus source address/port; excess bytes are discarded, including when the destination buffer is empty. Nonblocking receives report no result, and socket/OS errors remain possible. Boundaries do not imply reliable delivery. | [D147](#source-d147) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | partial | net/dns queries an explicit resolver, with recursion and IPv4/IPv6 selection; nameserver discovery uses platform-specific mechanisms. The selected contract does not establish cache TTLs, cancellable lookup deadlines or a universal address-selection policy; these are unqualified, not absent. | [D148](#source-d148) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | standard_library | net/url parses URL components and encodes/decodes query data, with documented percent/relative-resolution and platform file-URL behavior. Valid syntax is not destination authorization: schemes, redirects, credentials, resolved addresses and rebinding require separate policy. | [D149](#source-d149) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | standard_library | The distribution OpenSSL wrapper depends on native libraries. ssl-connect defaults to insecure auto; secure mode enables chain/hostname checks and default trust sources. Custom contexts can change verification, roots and protocol policy, so a successful TLS connection alone is insufficient assurance. | [D150](#source-d150) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | third_party | http-easy wraps net/http-client and exposes status, headers and buffered bodies; stream? changes ownership. Its TLS defaults are secure. | [D151](#source-d151), [D150](#source-d150) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | standard_library | serve/servlet configures listening and dispatch; web-server safety limits bound request headers/body, multipart storage, concurrency and response waits. Limits are configurable and an unlimited form exists; reverse-proxy, authentication and production deployment are not supplied by the example alone. | [D152](#source-d152), [D155](#source-d155) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | third_party | http-easy streaming exposes response-output. Drain or close it; response-close! can fail after a one-second drain limit. Bound reads separately. | [D151](#source-d151) |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | third_party | http-easy per-origin pools default to 128 connections/600-second idle lifetime; leases wait at capacity. Sessions are thread-safe, not kill-safe. | [D151](#source-d151) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | third_party | http-easy defaults lease/connect/request waits to 5/5/30 seconds. Redirects restart timing; streaming body deadlines and remote-operation rollback are separate. | [D151](#source-d151) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | partial | http-easy bounds redirects (default 16), strips cross-origin Authorization and restricts authentication callbacks. Complete method-rewrite/destination-policy guarantees remain unqualified. | [D151](#source-d151) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | partial | net/cookies supplies RFC6265 matching and a list-backed jar; http-easy defaults to discarding cookies. Persistent storage and policy remain separate. | [D153](#source-d153), [D151](#source-d151) |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | partial | The separate rfc6455 provider documents frame/fragment send, streaming input, assembled receive and close. Its legacy-compatible API warns of receive/event ping stalls and ambiguous stream EOF. Outgoing fragment buffering is not a maximum received-message size or modern-API backpressure qualification. | [D154](#source-d154) |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | partial | csv-reading 3:5 parameterizes separators, quotes/doubling and newline handling; csv-writing emits quoted fields and permits unequal row lengths. Full malformed-quote rejection and table-schema guarantees were not established for the reader; eager conversion can retain the entire table. | [D157](#source-d157), [D158](#source-d158) |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | standard_library | xml reads/writes document trees and rejects inappropriate top-level element counts. Its documented scope omits DTD processing/validation and user-defined entity expansion; namespaces are uninterpreted. This narrows external-entity behavior but does not bound general input/tree size. | [D159](#source-d159) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | third_party | toml-lib parses TOML to symbol-keyed hashes/lists and Gregor date/time values, raising on invalid syntax/conflicting definitions. Upstream declares TOML 1.0.0. Generation is supported but exact formatting is explicitly unstable; parse validity is not application-schema validity. | [D160](#source-d160), [D161](#source-d161) |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | standard_library | file/gzip and file/gunzip supply gzip/deflate port pipelines with corruption errors and compression-level controls. Input/output buffering does not impose a decompressed-byte or CPU budget; the filename-based gunzip convenience also needs an explicit output-name policy. | [D162](#source-d162), [D163](#source-d163) |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | standard_library | file/untar and file/unzip extract with default absolute/up-directory and link-target checks; permissive mode relaxes guards. TAR filters can inspect entry sizes/types. Existing symlink races, aggregate bytes/entries and decompression work still need independent confinement and quotas. | [D164](#source-d164), [D165](#source-d165) |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | standard_library | db connection objects support common query and transaction operations across wire and FFI backends. Parameter/SQL/isolation support is backend-specific; ODBC requires a configured DSN/driver, and the neutral interface does not supply every engine. | [D166](#source-d166), [D167](#source-d167) |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | standard_library | sqlite3-connect supports file, private memory and temporary databases if the native SQLite library is available. Busy operations retry (default ten extra attempts at 0.1 seconds) then raise; engine version and OS-thread/place deployment remain separate from the Racket API version. | [D166](#source-d166) |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | standard_library | call-with-transaction commits on normal completion and rolls back/rethrows on exceptions, with documented nested-transaction restrictions. Isolation selection is backend-dependent; arbitrary cancellation or external side effects must not be treated as rollback-safe simply because a transaction wrapper exists. | [D167](#source-d167) |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | current-inexact-monotonic-milliseconds (since base 8.1.0.4) measures progress independently of adjustable wall time, from a process-specific origin. No shared epoch, exact resolution or portable suspend-accounting guarantee is credited. | [D168](#source-d168) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | third_party | Gregor moment construction offers explicit gap/overlap resolvers; most constructors raise by default, while date arithmetic can retain an offset. TZInfo uses installed tzdata preferentially or system zoneinfo; deployed IANA version must be recorded independently. | [D169](#source-d169), [D170](#source-d170) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | partial | racket/random crypto-random-bytes obtains bytes from /dev/urandom on Unix or RtlGenRand on Windows, distinct from random. The inspected public contract does not fully specify entropy-device/provider failure and blocking behavior; qualify the target implementation before security-sensitive deployment. | [D44](#source-d44) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | third_party | crypto supplies provider-selected one-shot/incremental digests and a separate keyed HMAC operation; get-digest can fail when unavailable. A checksum or unkeyed digest is not authentication, and neither substitutes for a password-derivation policy. | [D173](#source-d173), [D171](#source-d171) |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | third_party | racket-dogstatsd sends counters, gauges and histograms with sampling/tags to an external UDP agent. Aggregation/export are agent concerns; buffered metrics can retain an unsent tail. No delivery, tag-cardinality or exporter-memory bound is credited. | [D176](#source-d176) |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Raco catalogs/packages/dependencies use checksum identities; compatibility is a policy, not proof. | [S11](../profiles/racket.md#source-s11) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | Raco catalogs/packages/dependencies use checksum identities; compatibility is a policy, not proof. | [S11](../profiles/racket.md#source-s11) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | standard_library | RackUnit supplies independently expected checks and located case failures. | [S19](../profiles/racket.md#source-s19) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | tooling | DrRacket instrumentation and compiled caches differ from production execution. | [S15](../profiles/racket.md#source-s15) |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | DrRacket instrumentation and compiled caches differ from production execution. | [S15](../profiles/racket.md#source-s15) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | Interactive top-level evaluation differs from module compilation. | [S1](../profiles/racket.md#source-s1) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | partial | CS/Chez native compilation and BC/JIT/portable formats have different contracts. | [S15](../profiles/racket.md#source-s15) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | partial | CS/Chez native compilation and BC/JIT/portable formats have different contracts. | [S15](../profiles/racket.md#source-s15) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | partial | CS/Chez native compilation and BC/JIT/portable formats have different contracts. | [S15](../profiles/racket.md#source-s15) |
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

## Source D3

[Racket conditionals](https://docs.racket-lang.org/guide/conditionals.html)

Inspected: IF selects one branch; only #f is false and the else expression is required.

Limits: Base Racket forms, not every #lang extension; no execution performed.

## Source D4

[Racket escape continuations](https://docs.racket-lang.org/reference/cont.html)

Inspected: call/ec and let/ec restrict escape continuations to dynamic extent.

Limits: Does not assert an intrinsic RETURN keyword or unrestricted continuation use across barriers.

## Source D1

[Racket pairs and lists](https://docs.racket-lang.org/reference/pairs.html)

Inspected: Immutable pair-based lists; mutable-pair distinction and list operations.

Limits: Selected primary-documentation review only; no runtime, performance or security qualification.

## Source D2

[Racket local binding](https://docs.racket-lang.org/guide/let.html)

Inspected: LET/LET*/LETREC binding order, lexical shadowing and named LET.

Limits: Selected primary-documentation review only; no runtime, performance or security qualification.

## Source D5

[Racket Reference: local binding](https://docs.racket-lang.org/reference/let.html)

Inspected: let, named let, let*, letrec and let-values evaluation, scope, distinct identifiers, fresh locations and premature-reference/assignment error.

Limits: 9.3-labelled rolling Reference; letrec check change explicitly dated 6.0.1.2; base forms, not every #lang.

## Source D6

[Racket Reference: assignment](https://docs.racket-lang.org/reference/set_.html)

Inspected: Ordinary set! evaluates RHS and updates location; imported identifiers and undefined variables rejected; set!-transformer exception.

Limits: 9.3-labelled rolling Reference; ordinary variable assignment distinguished from macro-defined assignment transformers.

## Source D7

[Racket Reference: iterations and comprehensions](https://docs.racket-lang.org/reference/for.html)

Inspected: for sequence evaluation, shortest zip, zero-clause single iteration, guards, #:break/#:final scope, collection results and continuation-sensitive vector construction.

Limits: 9.3-labelled rolling Reference; sequences can run user effects; no universal cleanup or cost guarantee.

## Source D8

[Racket Guide: dynamic binding](https://docs.racket-lang.org/guide/parameterize.html)

Inspected: Parameter procedures, dynamic extent, exception restoration, returned closure example, thread-local parameterization and tail body.

Limits: 9.3-labelled rolling Guide; parameter identifier remains lexical; not implicit dynamic lookup for ordinary locals.

## Source D9

[Sogaard control package manual](https://docs.racket-lang.org/control-manual/index.html)

Inspected: History through 2.0; while, until, dotimes final expression, tagged-begin/go/return and begin/goto complete descriptions and examples.

Limits: Separately required control package, not racket/control or base syntax. Manual host label 9.3 is not package release. Until prose repeats on true but example stops on true; polarity unqualified. Fixed source retrieval failed; no installation or execution.

## Source D10

[Rosette Essentials](https://docs.racket-lang.org/rosette-guide/ch_essentials.html)

Inspected: Assertions/assumptions, verify counterexamples, bitwidth approximation and symbolic-evaluation finitization with assert versus assume fuel policies.

Limits: Rolling provider guide; solver checks depend on modeled domains and finitization. Not evidence of an automatic invariant/variant facility or unrestricted termination proof.

## Source D11

[Racket Reference: procedure applications](https://docs.racket-lang.org/reference/application.html)

Inspected: Ordinary #%app evaluates procedure and arguments left-to-right, checks positional/keyword acceptance and shares result continuation.

Limits: 9.3-labelled rolling Reference; language extensions can replace #%app; selected semantics are not CS/BC performance measurements.

## Source D12

[Racket Guide: module assignment and redefinition](https://docs.racket-lang.org/guide/module-set.html)

Inspected: Importer assignment prohibition, defining-module mutation visibility, constant module identifiers when no set!, reflective redefinition and compile-enforce-module-constants.

Limits: 9.3-labelled rolling Guide; binding constancy is not deep object immutability or mandatory compile-time evaluation; reflective enforcement can be disabled.

## Source D13

[Racket package catalog: control provenance](https://pkgs.racket-lang.org/package/control)

Inspected: Package source, modules and catalog checksum 51bc2319c07a06b1275a231c8ccfc433a8f34258; metadata separates package from base.

Limits: Catalog snapshot last checked 2025-06-05; checksum used for attempted raw-source retrieval only, not verified installed/released source or current test qualification.

## Source D14

[Racket struct declarations](https://docs.racket-lang.org/reference/define-struct.html)

Inspected: struct constructors, named fields, mutable/auto fields, guards, transparency and subtype options.

Limits: Rolling Reference labelled 9.3; runtime fields/contracts, not Typed Racket static field declarations.

## Source D15

[Racket match reference](https://docs.racket-lang.org/reference/match.html)

Inspected: Ordered clauses and no-match exception; #:when, or binding agreement, app and ? views, repeated pattern evaluation and match binding forms.

Limits: Rolling 9.3 Reference; racket/match syntax, not arbitrary #lang exhaustiveness or callback purity.

## Source D16

[Racket struct-copy](https://docs.racket-lang.org/reference/struct-copy.html)

Inspected: Shallow field copying, left-to-right replacement evaluation, instance checks and supertype copy behavior.

Limits: Rolling Reference; fresh outer structure is not deep copying or subtype preservation.

## Source D17

[PLAI language: data and type-case](https://docs.racket-lang.org/plai/plai-scheme.html)

Inspected: define-type variant field contracts and #:immutable; type-case field binding, compile-time missing-variant and unreachable-else errors.

Limits: plai-lib/#lang plai companion language, not base Racket or universal Typed Racket checking; installed package release not verified.

## Source D18

[Racket vectors](https://docs.racket-lang.org/reference/vectors.html)

Inspected: Fixed size, mutable/immutable vectors, constant-time indexed operations, make-vector sharing and for/vector fresh-computation example; vector-sort and vector-sort! contracts.

Limits: Rolling Reference; sort stability/key rules documented, but no universal allocation-failure rollback or auxiliary-space bound.

## Source D19

[Racket sequence views](https://docs.racket-lang.org/reference/sequences.html)

Inspected: in-list/in-mlist and in-vector with start/stop/step, range checks and mutation visibility.

Limits: Rolling Reference; sequence traversal is not an owning random-access slice or snapshot.

## Source D20

[Racket unsafe operations](https://docs.racket-lang.org/reference/unsafe.html)

Inspected: Safe argument checks, unsafe-vector-ref/set! and invalid-input crash/corruption warning; inspector restrictions.

Limits: Rolling Reference; unchecked operations require caller preconditions, not a safe fast-path guarantee.

## Source D21

[Racket hash tables](https://docs.racket-lang.org/reference/hashtables.html)

Inspected: Equality modes, mutable/immutable tables, immutable O(log N), key hashing costs; mutated-key hazards, iteration mutation and lock caveats.

Limits: Rolling Reference; effectively constant address-space argument is not an input-independent asymptotic proof or transactional traversal.

## Source D22

[Racket sets](https://docs.racket-lang.org/reference/sets.html)

Inspected: racket/set generic/list/hash-based sets, equality modes, mutable/immutable and weak variants; hash-set cost scope.

Limits: Rolling Reference; equality/hash costs and mutable members remain caller concerns.

## Source D23

[Racket growable vectors](https://docs.racket-lang.org/data/gvector.html)

Inspected: data/gvector indexed growth, amortized add, linear insertion/removal, ref failure/default and in-gvector mutation/snapshot alternative.

Limits: data-lib manual labelled 9.2, not evidence every installed release matches; not thread-safe.

## Source D24

[Racket skip lists](https://docs.racket-lang.org/data/skip-list.html)

Inspected: Ordered key domain, probabilistic logarithmic operations, mutable key/thread restrictions; strict/inclusive bound iterators and deleted-iterator behavior.

Limits: data-lib rolling manual; expected bounds assume constant comparison and do not establish worst-case time.

## Source D25

[Racket binary heaps](https://docs.racket-lang.org/data/Binary_Heaps.html)

Inspected: data/heap min-heap comparator, add/remove-min costs, empty minimum failure and thread restriction; heap-sort! in-place vector API.

Limits: data-lib rolling manual; heap-sort! name alone does not establish equal-key instability or workspace bounds; attempted source retrieval did not expose implementation.

## Source D26

[Double-linked ring package](https://docs.racket-lang.org/double-linked-ring/index.html)

Inspected: Explicit doubly linked representation, current element, next!/prev!, insertion/removal and empty errors.

Limits: Third-party double-linked-ring manual labelled 9.2; circular current-position API, not embedded user-node ownership or validated package release.

## Source D27

[Purely functional deques](https://docs.racket-lang.org/functional-data-structures/Deques.html)

Inspected: pfds/deque/bankers: both-end operations, lazy/memoized amortized O(1), head/last/tail/init empty errors.

Limits: Third-party pfds manual, not base Racket; selected deque operations only. Manual explicitly warns fold functions can be incorrect for noncommutative operations; no provider-wide qualification.

## Source D28

[Math array definitions](https://docs.racket-lang.org/math/array_defs.html)

Inspected: Shape vector, rank, product size including rank zero, valid multidimensional indexes and index-to-element procedure representation.

Limits: math-lib rolling manual; array abstraction need not be a contiguous eager buffer.

## Source D29

[Math array types](https://docs.racket-lang.org/math/array_types.html)

Inspected: Array versus Settable-Array variance and Mutable-Array backing vector/strict representation.

Limits: math-lib rolling manual; only Mutable-Array has this inspected vector-backed representation.

## Source D30

[Math array indexing](https://docs.racket-lang.org/math/array_indexing.html)

Inspected: array-ref/set! bounds, index-array mapping, slices and unspecified ordering for duplicate writes.

Limits: math-lib rolling manual; general slices may compute or materialize under strictness settings, not a blanket zero-copy promise.

## Source D31

[Math statistics selection](https://docs.racket-lang.org/math/stats.html)

Inspected: quantile/median rank rule; unweighted quickselect versus weighted sort-samples, endpoint and probability contract.

Limits: math-lib rolling manual; selection mechanism established, worst-case time and workspace not qualified.

## Source D32

[SRFI-43 vector operations](https://docs.racket-lang.org/srfi/srfi-std/srfi-43.html)

Inspected: Final 2004-10-26 specification, vector-binary-search signed comparator and index/#f result contract.

Limits: Racket-hosted SRFI specification inspected; wrapper page retrieval failed, so installed srfi/43 conformance, exact complexity and duplicate-choice behavior remain unqualified.

## Source D33

[Racket scalar characters](https://docs.racket-lang.org/reference/characters.html)

Inspected: Unicode scalar range, integer conversions and char-grapheme-step streaming state.

Limits: Racket 9.3-labelled rolling reference; release data version established separately.

## Source D34

[Racket string operations](https://docs.racket-lang.org/reference/strings.html)

Inspected: substring, normalization, grapheme spans/counts, string-find, split/join, ~a and ~r contracts.

Limits: Rolling reference; string-find added 8.15.0.7, grapheme APIs 8.6.0.2; not byte/display-column indexing.

## Source D35

[Racket bytes and encoding conversion](https://docs.racket-lang.org/reference/bytestrings.html)

Inspected: Byte representation; UTF-8 and Latin-1 decoding; named converters, partial statuses, end/reset and output limits.

Limits: Rolling reference; installed converter availability and locale encodings are platform dependent.

## Source D36

[Racket encoding and locale scope](https://docs.racket-lang.org/reference/encodings.html)

Inspected: UTF-8 port replacement, current-locale, host locale names and C locale.

Limits: Rolling reference does not bind a portable natural-language collation-data release.

## Source D37

[Racket 9.2 release Unicode version](https://github.com/racket/racket/releases)

Inspected: v9.2 entry states Unicode 17.0 for character/string operations; v8.18 entry instead says Unicode 16.0.

Limits: Release-specific data statement distinguished from rolling 9.3-labelled API documentation.

## Source D38

[Scribble text expression escapes](https://docs.racket-lang.org/scribble-pp/text.html)

Inspected: Text Generation 1.1/1.2: #lang scribble/text, @ expression witnesses, recursive output, void/#f suppression.

Limits: scribble-text-lib language extension; not ordinary quoted-string interpolation.

## Source D39

[Racket regular expressions](https://docs.racket-lang.org/reference/regexp.html)

Inspected: regexp versus pregexp syntax, backreferences/properties/\X, text-byte mixing and result index units.

Limits: Rolling built-in engine contract; no universal time/space bound established.

## Source D40

[Racket MIME Base64](https://docs.racket-lang.org/net/base64.html)

Inspected: base64 encode/decode and streaming APIs, new byte results, line separators and '=' termination.

Limits: base package MIME contract; detailed permissive behavior checked in separately scoped implementation.

## Source D41

[Racket Base64 implementation](https://raw.githubusercontent.com/racket/racket/master/racket/collects/net/base64.rkt)

Inspected: decode-stream and decode scan loops skip nonalphabet bytes, stop at first '=', discard incomplete residual bits; encoder final groups pad '='.

Limits: Rolling unpinned master inspection, not a released implementation qualification.

## Source D42

[Racket numeric tower and formats](https://docs.racket-lang.org/reference/numbers.html)

Inspected: Exactness, bignum/rational/complex domains, fixnum widths, flonum formats and exceptional comparisons.

Limits: Rolling Racket reference; CS/BC word widths and optional single-flonum support differ.

## Source D43

[Racket checked and wrapping fixnums](https://docs.racket-lang.org/reference/fixnums.html)

Inspected: fx arithmetic exception; fx+/wraparound, fx-/wraparound, fx*/wraparound, fxlshift/wraparound; logical right shift.

Limits: Rolling reference; fxrshift/logical added 8.8.0.5. Operations do not establish saturating endpoints.

## Source D44

[Racket generic numeric contracts](https://docs.racket-lang.org/reference/generic-numbers.html)

Inspected: arithmetic-shift; number/string conversion; integer/IEEE byte conversion; sqrt/expt/log/trig and complex construction.

Limits: Rolling reference; exact and inexact domains differ, and generic transcendental accuracy has no uniform bound here.

## Source D45

[Scramble decimal provider](https://docs.racket-lang.org/scramble/decimal.html)

Inspected: decimal unscaled/scale representation; real->decimal, decimal-adjust, +,-,*; rounding and mixed-real counterexamples.

Limits: External scramble-lib; APIs added 0.4, rolling manual inspected, installed version not certified.

## Source D46

[Racket flonum vectors](https://docs.racket-lang.org/reference/flonums.html)

Inspected: Flonum Vectors: homogeneous storage, scalar access, iteration and comparison with ffi/vector.

Limits: Storage/iteration route investigated; does not establish a SIMD lane-operation API.

## Source D47

[Racket FFI homogeneous vectors](https://docs.racket-lang.org/foreign/homogeneous-vectors.html)

Inspected: Safe Homogenous Vectors introduction and u8/s8 access and C-pointer bindings.

Limits: Second SIMD route: foreign-memory element types do not themselves prove hardware lane operations.

## Source D48

[Racket math/base scope](https://docs.racket-lang.org/math/base.html)

Inspected: Elementary functions, sum precision, random integer APIs and error measurement sections.

Limits: Second saturation route investigated; no endpoint-clamping arithmetic contract established by these inspected APIs.

## Source D49

[Racket printed numeric round trips](https://docs.racket-lang.org/reference/printing.html)

Inspected: Printing Numbers: exact integers/rationals, exceptional numbers and finite double read-back equality constraint.

Limits: Reader-mode dependent numeric round trip, not original spelling, payload preservation or arbitrary precision formatting.

## Source D50

[Racket lambda argument and closure semantics](https://docs.racket-lang.org/reference/lambda.html)

Inspected: kw-formals grammar, fresh lexical locations, ordered call-time defaults, keyword/arity errors and case-lambda restrictions.

Limits: Rolling 9.3-labelled base Reference; not all #lang forms or Typed Racket static typing.

## Source D51

[Racket procedure application helpers](https://docs.racket-lang.org/reference/procedures.html)

Inspected: apply positional-list and explicit-keyword contract, compose arity/result flow, curry/curryr accumulation and keyword support since 7.0.0.7.

Limits: Base/racket/function APIs; arity-dependent currying is not an unconditional one-step partial call.

## Source D52

[Racket lazy streams](https://docs.racket-lang.org/reference/streams.html)

Inspected: stream-cons forcing/memoization/error behavior, eager switches, stream-map/filter/fold and for/stream; infinite realization/false-prefix nontermination.

Limits: Rolling base racket/stream API; #:eager since 8.0.0.12, multiple-valued elements since 8.8.0.7. No universal fusion or memory bound.

## Source D53

[Contract Miscellanea at-most-once construction](https://docs.racket-lang.org/contract-etc/index.html)

Inspected: Experimental warning; apply/c and the full apply-at-most-once/c counter construction, second-call contract failure.

Limits: Third-party contract-etc-lib; manual host 9.3 is not package release. Runtime protected boundary only, no static affine type or concurrent counter proof.

## Source D54

[Qi fusion and effect-order witness](https://docs.racket-lang.org/qi/When_Should_I_Use_Qi_.html)

Inspected: Section 10.3 filter-map flow: one traversal, no intermediate list, output allocation and differing effect order with impure callbacks.

Limits: Unpinned qi-lib manual; documented transformation, not reproduced speed or memory measurements.

## Source D55

[Qi list-operation fusion scope](https://docs.racket-lang.org/qi/List_Operations.html)

Inspected: qi/list package and supported producer/transformer/consumer syntax, including map/filter/folds; deforestation scope.

Limits: Third-party qi-lib compiler extension; not automatic base Racket stream fusion or installed-version qualification.

## Source D56

[Racket asynchronous channel traversal construction](https://docs.racket-lang.org/reference/async-channel.html)

Inspected: Blocking get, bounded/unbounded buffers and complete server thread/let-loop example with quit sentinel.

Limits: Base racket/async-channel; channel-driven thread suspension rather than a named async iterator protocol; no producer cancellation from abandonment.

## Source D57

[Racket multiple result values](https://docs.racket-lang.org/reference/values.html)

Inspected: values zero/multiple results and call-with-values receiver-arity example; let-values/define-values receivers.

Limits: Base language/library result convention, not implicit tuple packaging.

## Source D58

[Racket file resource dynamic extent](https://docs.racket-lang.org/reference/file-ports.html)

Inspected: File ports need explicit close even when unreachable; call-with-input-file* closes on return, continuation escape and prompt abort.

Limits: Rolling host-file API; lexical traversal ownership is distinct from a suspended generator's resource lifetime.

## Source D59

[Racket class and interface model](https://docs.racket-lang.org/reference/mzlib_class.html)

Inspected: Class fields, methods, initialization, single superclass and explicitly implemented interfaces; library inclusion.

Limits: Racket 9.3-labelled rolling manual; racket/class is included by racket, not racket/base.

## Source D60

[Racket interface declarations and defaults](https://docs.racket-lang.org/reference/createinterface.html)

Inspected: interface grammar, superinterfaces, default implementations, duplicate-default-origin conflicts and explicit override requirements.

Limits: Rolling base reference; interface defaults added in base 8.17.0.4; no super calls from a default body.

## Source D61

[Racket generic interfaces](https://docs.racket-lang.org/reference/struct-generics.html)

Inspected: define-generics receiver argument, #:defaults/fast-defaults/fallbacks/requires, printable and string+num wrapper examples.

Limits: Generic definitions and struct method tables; defaults at abstraction definition are not retroactive mutation of a preexisting interface.

## Source D62

[Typed Racket class and object types](https://docs.racket-lang.org/ts-reference/Typed_Classes.html)

Inspected: Experimental warning, supported forms, Class/Object/Instance and independently constructed point object witness.

Limits: Typed Racket dialect, not ordinary Racket static checking; experimental interaction compatibility is not promised.

## Source D63

[Racket dictionary method protocol](https://docs.racket-lang.org/reference/dicts.html)

Inspected: gen:dict alist construction, dict-ref/set/set! contracts, optional unsupported primitive methods and functional versus destructive update.

Limits: Base racket/dict API, not bracket-index syntax; key validity and mutability can raise contract failures.

## Source D64

[Racket surrogate delegation](https://docs.racket-lang.org/reference/Surrogates.html)

Inspected: surrogate host private delegate, set-surrogate lifecycle, forwarding with original receiver and super procedure; complete generated override witness.

Limits: Base racket/surrogate library; delegate replacement is not stack-frame or object-layout migration.

## Source D65

[Racket class reflection, identity and sealing](https://docs.racket-lang.org/reference/objectutils.html)

Inspected: object=? with contracted objects, is-a? nominal tests, inspector-controlled reflection, class-seal/unseal callbacks and keys.

Limits: Sealing controls instantiation/new members through supplied callbacks; not automatically a finite permitted-subclass enumeration.

## Source D66

[Racket object and class contracts](https://docs.racket-lang.org/reference/Object_and_Class_Contracts.html)

Inspected: class/c external/internal method and field contracts, dependent receiver constraints and boundary-limited enforcement.

Limits: Runtime checks of user-specified predicates, not automatic proofs of every law; #:opaque constrains visible members, not a new abstract type.

## Source D67

[Racket opaque and transparent structure semantics](https://docs.racket-lang.org/guide/define-struct.html)

Inspected: Opaque defaults, module-hidden representation bindings, transparent/custom equality and generative structure identities.

Limits: Rolling Guide; opaque to clients does not override privileged inspectors; immutable fields can contain mutable values.

## Source D68

[Algebraic Racket explicit classes and instances](https://docs.racket-lang.org/algebraic/class_core.html)

Inspected: Minimal member sets/defaults, StringEq/NumberEq instances and lexical with-instance/instantiate operator bindings.

Limits: Third-party Algebraic Racket manual; explicit value-level instance selection, not evidence of static type-constraint inference or qualified installed release.

## Source D69

[Racket identifier getter/setter construction](https://docs.racket-lang.org/guide/pattern-macros.html)

Inspected: Sections 16.1.5-16.1.7: val/val2 and complete define-get/put-id assignment-transformer witness.

Limits: Documented macro construction giving identifier-like access, not built-in per-object dot-property syntax.

## Source D70

[Racket dynamic module loading](https://docs.racket-lang.org/reference/Module_Names_and_Loading.html)

Inspected: Dynamic Module Access: dynamic-require phase/namespace instantiation, symbol exports, failure thunk, protected exports and shared-registry race warning.

Limits: Rolling module loader; syntax-thunk change in base 8.16.0.3 is scoped separately from stable plugin ABI.

## Source D71

[Racket interactive reload](https://docs.racket-lang.org/reference/interactive.html)

Inspected: dynamic-rerequire timestamp tracking, transitive reload and first-loaded-through-this-loader restriction.

Limits: Base racket/rerequire, intended for interactive use; no automatic retained-value or active-frame migration promise.

## Source D72

[Racket runtime C API implementation boundary](https://docs.racket-lang.org/inside/index.html)

Inspected: Overview explicitly separates CS and BC C interfaces and describes embedding/extension scope.

Limits: 9.3-labelled manual overview only; no inspected versioned plugin ABI guarantee, complemented by actual foreign-interface declarations.

## Source D73

[Swindle alternative route](https://docs.racket-lang.org/swindle/index.html?viewClass=Print)

Inspected: Official hosted overview identifies separate #lang swindle and CLOS-like TinyCLOS lineage; follow-up author manual failed to load.

Limits: Overview is not a verified multiple-dispatch, retroactive-conformance or conflict-resolution contract; investigated route only.

## Source D74

[Racket identity and mutable equality counterexamples](https://docs.racket-lang.org/reference/Equality.html)

Inspected: eq? identity; mutable-box-in-immutable-struct examples for equal-mode/hash show shallow immutability limitation.

Limits: Rolling reference; equality protocol obligations do not establish alias independence or prove supplied equality/hash laws.

## Source D75

[Typed Racket type constructors](https://docs.racket-lang.org/ts-reference/type-ref.html)

Inspected: Singleton types, Pairof/Listof, U, intersection, case->, All, Some and type application.

Limits: Rolling 9.3-labelled manual; selected type contracts, not every runtime boundary or inferred performance.

## Source D76

[Typed Racket polymorphism and subtyping](https://docs.racket-lang.org/ts-guide/types.html)

Inspected: 4.8 function subtyping; 4.9 type constructors, parametric structures and polymorphic list-length.

Limits: Typed Racket dialect; type constructors and types are distinct.

## Source D77

[Typed Racket inference and boundary caveats](https://docs.racket-lang.org/ts-guide/caveats.html)

Inspected: 8.2 higher-order inference failure/inst; 8.3 contract generation; 8.4 generic-interface limitation; 8.5 invariant boxes; 8.6 phase checking.

Limits: Rolling 9.3 guide; limitations do not establish ecosystem-wide absence.

## Source D78

[Typed Racket annotations and local inference](https://docs.racket-lang.org/ts-guide/more.html)

Inspected: 3.2 inferred local bindings, constants and loop initializers.

Limits: Selected annotation rules, not a principal global inference guarantee.

## Source D79

[Plait type checking and inference](https://docs.racket-lang.org/plait/Type_Checking_and_Inference.html)

Inspected: HM-style generalization, mutual top-level definitions, value restriction, polymorphic recursion/fuel and assignment restrictions.

Limits: Separate #lang plait, not Typed Racket or base Racket; rolling manual.

## Source D80

[Typed Racket optional optimization](https://docs.racket-lang.org/ts-guide/optimization.html)

Inspected: Numeric, list and vector type-driven optimizations; disable mechanisms and Optional mode limitation.

Limits: No universal monomorphization, speed, allocation or binary-size guarantee.

## Source D81

[Typed Racket experimental refinements](https://docs.racket-lang.org/ts-reference/Experimental_Features.html)

Inspected: Refinement, Refine propositions, linear arithmetic, dependent arrows and safe-ref example; define-new-subtype.

Limits: Explicitly experimental; restricted logical language and no runtime discrimination for new subtypes.

## Source D82

[Typed Racket special forms](https://docs.racket-lang.org/ts-reference/special-forms.html)

Inspected: Typed struct; productive define-type aliases; cast; inst; row-inst Class/Row witness; require/typed opaque types and signatures.

Limits: 9.3-labelled rolling reference; higher-order boundary contracts cost runtime work and some types cannot become contracts.

## Source D83

[Cur language and trust boundary](https://docs.racket-lang.org/cur/index.html)

Inspected: Cur overview and trusted Curnel versus untrusted phase-1 Racket metaprograms.

Limits: Separate cur-lib research language; hosted manual label is not package release or base-Racket proof qualification.

## Source D84

[Cur core forms](https://docs.racket-lang.org/cur/Curnel_Forms.html)

Inspected: Type universes, lambda/Pi type-function argument example, data/elim, strict positivity and cur-axiom.

Limits: Current hosted manual with historical 0.20 change markers; axioms extend assumptions. No arbitrary Racket execution proof.

## Source D85

[Cur indexed equality construction](https://docs.racket-lang.org/cur/Equality.html)

Inspected: Paulin-Mohring equality constructor result, elimination, symmetry and transitivity.

Limits: cur/stdlib/equality construction; manual has failed :: examples, so no blanket executable-example qualification.

## Source D86

[Racket module declaration syntax](https://docs.racket-lang.org/guide/Module_Syntax.html)

Inspected: module and #lang expansion; imports/exports; declaration versus instantiation; submodule independence.

Limits: Base racket/racket/base semantics; other #lang syntaxes can differ.

## Source D87

[Racket import naming controls](https://docs.racket-lang.org/guide/module-require.html)

Inspected: require, only-in, rename-in, prefix-in and except-in; duplicate bindings and top-level distinction.

Limits: Module binding names, not filesystem/package-version isolation.

## Source D88

[Racket export controls](https://docs.racket-lang.org/guide/module-provide.html)

Inspected: provide, explicit/default-private exports, rename-out and prefix-out.

Limits: Export naming control, not a universal security sandbox.

## Source D89

[Racket signatures and units construction](https://docs.racket-lang.org/guide/Signatures_and_Units.html)

Inspected: toy-factory^ separate signature file, factory/store units and imports/exports.

Limits: racket/unit interface construction, not ML-style automatic static functor elaboration.

## Source D90

[Racket unit and signature reference](https://docs.racket-lang.org/reference/creatingunits.html)

Inspected: unit imports/exports, init-depend and define-signature contracts and internal-use boundary.

Limits: First-class units; signatures and runtime linking checks are not proof of user laws.

## Source D91

[Racket compound units](https://docs.racket-lang.org/reference/compoundunits.html)

Inspected: compound-unit link matching, delayed invocation, linking errors and init-depend/order checks.

Limits: Construction does not invoke bodies; initialization dependencies constrain valid cycles.

## Source D92

[Racket units versus modules](https://docs.racket-lang.org/guide/unit_versus_module.html)

Inspected: Separate compilation, module cycles prohibition versus cyclic unit fragments and parameterization.

Limits: Affirmative scope distinction: base modules and first-class units are different mechanisms.

## Source D93

[Turnstile linear example investigation](https://pkgs.racket-lang.org/package/turnstile-example)

Inspected: Indexed package file inventory includes linear and channel examples; attempted upstream lin.rkt and lin+chan.rkt raw routes failed.

Limits: Catalog names alone do not establish exact-once or session checking; source bodies remain unqualified.

## Source D94

[Turnstile type-system construction reference](https://docs.racket-lang.org/turnstile/The_Turnstile_Reference.html)

Inspected: Indexed define-type-constructor and typed-syntax/variance mechanism; secondary route for advanced-type gaps.

Limits: Only indexed selected reference content obtained in this pass; generic macro extensibility is not a capability witness.

## Source D95

[Racket pointer allocation, stability and finalizers](https://docs.racket-lang.org/foreign/foreign_pointer-funcs.html)

Inspected: ptr-ref/ptr-set!, malloc modes, free, immobile cells, and register-finalizer alias/capture/place-exit restrictions.

Limits: 9.3-labelled rolling manual; CS/BC modes differ; atomic allocation means no pointer tracing, not atomic memory access.

## Source D96

[Racket custodian shutdown registration](https://docs.racket-lang.org/foreign/Custodian_Shutdown_Registration.html)

Inspected: Weak/ordered registration, atomic shutdown callback, at-exit option and register-finalizer-and-custodian-shutdown once-only combination.

Limits: Rolling foreign library; resource grouping is not evidence of an allocation arena or suspendable shutdown.

## Source D97

[Racket break handling](https://docs.racket-lang.org/reference/breakhandler.html)

Inspected: Queued disabled breaks, dynamic-wind pre/post break masking, and semaphore-wait/enable-break acquisition distinction.

Limits: 9.3-labelled rolling Reference; break delivery is not a deadline or a guarantee for kill-thread/process death.

## Source D98

[Racket custodians](https://docs.racket-lang.org/reference/custodians.html)

Inspected: custodian-shutdown-all resource list; memory accounting and custodian-limit-memory timing/overshoot/CGC limits.

Limits: Rolling Reference; close/kill grouping differs from deterministic user cleanup and hard allocation caps.

## Source D99

[Racket boxes and compare-and-set](https://docs.racket-lang.org/reference/boxes.html)

Inspected: set-box! mutability contract; box-cas! eq? comparison, spurious failure and hardware support qualification.

Limits: Rolling base library; box contents can alias and CAS does not supply device access semantics.

## Source D100

[Racket machine memory order](https://docs.racket-lang.org/reference/memory-order.html)

Inspected: Weak-order parallel execution; CAS and memory-order-acquire/release fences and synchronization operations.

Limits: Rolling Reference; no blanket sequential-consistency or MMIO guarantee inferred.

## Source D101

[Racket collector controls](https://docs.racket-lang.org/reference/garbagecollection.html)

Inspected: collect-garbage major/minor/incremental distinctions, incremental request expiration and variant/cost restrictions.

Limits: Rolling Reference; incremental requests are hints and may increase memory or minor pause cost.

## Source D102

[Racket threads and termination](https://docs.racket-lang.org/reference/threads.html)

Inspected: kill-thread, suspend-to-kill, nested-thread break transfer and unreachable blocked threads.

Limits: Rolling Reference including newer parallel-thread notes; built-in kill safety is not universal user cleanup.

## Source D103

[Racket semaphore dynamic scope](https://docs.racket-lang.org/reference/semaphore.html)

Inspected: call-with-semaphore acquisition, release on escape, continuation barrier and semaphore-wait/enable-break.

Limits: Rolling base library; cooperative locking is not a borrow checker or protection against unguarded aliases.

## Source D104

[Racket weak boxes](https://docs.racket-lang.org/reference/weakbox.html)

Inspected: make-weak-box and weak-box-value cleared-reference fallback.

Limits: Rolling base library; weak reachability does not provide a cleanup deadline.

## Source D105

[Racket wills and executors](https://docs.racket-lang.org/reference/willexecutor.html)

Inspected: Readiness, explicit will-execute, reverse registration order, cycle readiness and renewed reachability/resurrection.

Limits: Rolling base library; callback availability is not deterministic scope cleanup.

## Source D106

[Racket FFI function types](https://docs.racket-lang.org/foreign/foreign_procedures.html)

Inspected: ABI/varargs, blocking callouts, callback keep modes, atomic/async-apply restrictions and callback exception escape.

Limits: Rolling foreign library; retained callbacks require explicit reachability, thread support and foreign quiescence before release.

## Source D107

[Racket C struct layout](https://docs.racket-lang.org/foreign/C_Struct_Types.html)

Inspected: define-cstruct alignment and explicit field offset forms; real C storage and temporary callback argument lifetime.

Limits: Rolling FFI; declarations must match the actual platform ABI, not portable wire layout by default.

## Source D108

[Racket executable embedding](https://docs.racket-lang.org/raco/exe.html)

Inspected: raco exe and compiler/embed copy/embed runtime and dependency modules; --orig-exe and shared-library caveats.

Limits: 9.3-labelled rolling manual; standalone distribution is not demonstrated freestanding runtime-free execution.

## Source D109

[Inside Racket C API boundaries](https://docs.racket-lang.org/inside/index.html)

Inspected: Runtime responsibilities and distinct CS versus BC embedding/extension interfaces.

Limits: 9.3-labelled manual introduction only; no OS-free configuration established.

## Source D110

[Racket BC memory cooperation](https://docs.racket-lang.org/inside/im_memoryalloc.html)

Inspected: 3m tracing/fixup and root registration; scheme_dont_gc_ptr/scheme_gc_ptr_ok reference count and movement warning.

Limits: BC embedding API only, not automatic reference counting of ordinary Racket bindings or a CS pinning API.

## Source D111

[Racket virtual machine primitives](https://docs.racket-lang.org/foreign/vm.html)

Inspected: vm-primitive/vm-eval, backend-dependent availability and call-with-system-wind bridge.

Limits: Rolling unsafe facility, introduced 7.6.0.7; evaluator access is not an inspected constrained inline-assembly mechanism.

## Source D112

[Racket exception handlers](https://docs.racket-lang.org/reference/exns.html)

Inspected: raise, call-with-exception-handler, with-handlers and built-in exn fields; propagation versus continuation barriers.

Limits: 9.3-labelled rolling Reference; handling does not supply named recovery restarts or a checked throws signature.

## Source D113

[Rebellion explicit option values](https://docs.racket-lang.org/rebellion/Option_Values.html)

Inspected: present/absent, option-case, option/c and hash-ref-option witness.

Limits: External rebellion package; hosted manual label is not a package release; dynamic contracts, not static exhaustiveness.

## Source D114

[Rebellion result alternatives](https://docs.racket-lang.org/rebellion/Results.html)

Inspected: success/failure, result/c, result-case and result body exception wrapping.

Limits: External rebellion; selected 9.1-labelled hosted manual, no installation or compatibility qualification.

## Source D115

[Effect Racket handlers and effect contracts](https://docs.racket-lang.org/effect-racket/index.html)

Inspected: Store and amb witnesses; deep continue/shallow continue*, ->e, dependent->e and pure/c rejection.

Limits: Explicitly unreleased effect-racket-lib; dialect seals higher-order cross-language imports, no static effect-row proof.

## Source D116

[Racket argument and result contracts](https://docs.racket-lang.org/guide/contracts-general-functions.html)

Inspected: Sections 7.3.5-7.3.7: case-> arities, real-sqrt/account argument-result dependencies and state-change contract witness.

Limits: Rolling 9.3 Guide; dynamic boundary monitoring, not whole-program proof.

## Source D117

[Racket security guards and retained ports](https://docs.racket-lang.org/reference/securityguards.html)

Inspected: Access checks, parent guards, initial ambient permissions and continued port access after guard changes.

Limits: Base runtime guard mechanism; no information-flow/noninterference theorem.

## Source D118

[Racket promise variants](https://docs.racket-lang.org/reference/Delayed_Evaluation.html)

Inspected: delay/force cached values and exceptions; delay/sync and delay/thread waiting/termination.

Limits: Base racket/promise; waiting is not OS-thread-free on every backend or child cancellation.

## Source D119

[Racket event waits and deadlines](https://docs.racket-lang.org/reference/sync.html)

Inspected: sync, sync/timeout, timeout example and alarm-evt wall/monotonic clock distinction.

Limits: Base Reference; timeout bounds waiting, not producer execution or real-time latency.

## Source D120

[Racket continuation-friendly parameters](https://docs.racket-lang.org/reference/parameters.html)

Inspected: Thread inheritance, continuation movement, fresh thread cells and make-parameter guard.

Limits: Base Reference; bound mutable values can still alias.

## Source D121

[Racket process exit contract](https://docs.racket-lang.org/reference/Exiting.html)

Inspected: exit dispatches current exit-handler; default executable handler flushes plumber and terminates process.

Limits: Default is replaceable; not a guaranteed uncatchable panic primitive in arbitrary embedding.

## Source D122

[Racket place isolation and message boundary](https://docs.racket-lang.org/reference/places.html)

Inspected: Separate VMs, message copying/conversion, permitted shared byte/fixnum/flonum arrays and place-enabled? fallback.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D123

[Actor-lib state and message handlers](https://docs.racket-lang.org/actor/index.html)

Inspected: define-actor counter construction, sequential method handlers, state/result transition and suspension/caller failure.

Limits: External actor-lib, rolling hosted manual; actor serialization does not deep-copy arbitrary aliases.

## Source D124

[Distributed places and restarters](https://docs.racket-lang.org/distributed-places/index.html)

Inspected: SSH/same-version configuration, spawn/supervise restart-on-exit, restarter retry/delay/reset/on-final-fail and node-send-exit.

Limits: Named distributed-places-lib component; selected rolling contracts, not arbitrary distributed delivery or durable workflow guarantees.

## Source D125

[Goblins transactional actor-state construction](https://docs.racket-lang.org/goblins/tutorial.html)

Inspected: Counter/bcom versus set! failure example, actormap peek/poke/turn/merge and immutable snapshot/restore.

Limits: External Goblins Racket provider, rolling tutorial; in-memory actor-state transactions are not arbitrary memory/I/O rollback or persisted histories.

## Source D126

[Racket future parallel loops](https://docs.racket-lang.org/reference/futures.html)

Inspected: future blocking/unsupported operations, CS/BC restrictions and for/async future per iteration with touch.

Limits: Rolling base API; potential concurrent execution is not a speedup, bounded-memory, or all-operation parallelism guarantee.

## Source D127

[Racket serializable structures and migrations](https://docs.racket-lang.org/reference/serialization.html)

Inspected: serializable-struct generated information, serialize failures, deserialization guard boundary and /versions 2D-to-3D point migration including cyclic construction.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D128

[Racket syntax-case computation](https://docs.racket-lang.org/guide/syntax-case.html)

Inspected: Transformer combines syntax pattern matching, templates and arbitrary expressions.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D129

[Racket binding-carrying syntax values](https://docs.racket-lang.org/guide/stx-obj.html)

Inspected: Syntax objects retain lexical/source information; syntax and datum representation distinction.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D130

[Racket syntax properties](https://docs.racket-lang.org/reference/stxprops.html)

Inspected: syntax-property structured data, preservation across marshalling and macro-origin property merging.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D131

[Racket concrete reader extension](https://docs.racket-lang.org/guide/hash-reader.html)

Inspected: five.rkt read/read-syntax construction consumes five characters and produces a replacement form before expansion.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D132

[Version-case conditional expansion](https://docs.racket-lang.org/version-case/index.html)

Inspected: Usage, examples and gotchas: version predicates select an expansion and enable conditional require/declarations.

Limits: External version-case-lib, Racket 6+ stated requirement; hosted rolling documentation, not a pinned package release.

## Source D133

[Raco dependency-based compilation](https://docs.racket-lang.org/raco/make.html)

Inspected: Source timestamp/hash and compiled-dependency hash checks trigger rebuilding bytecode.

Limits: Selected Racket build-tool contract; not live application-state repair or adversarial cache-corruption detection.

## Source D134

[Racket continuation context inspection](https://docs.racket-lang.org/reference/contmarks.html)

Inspected: continuation-mark-set->context yields an approximate stack trace unsuitable as reliable programmatic information.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D135

[Racket evaluation and compilation contexts](https://docs.racket-lang.org/reference/eval.html)

Inspected: eval/eval-syntax namespace behavior, compile/compile-syntax and compile-context-preservation-enabled optimization tradeoff.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D136

[Racket dynamic member access](https://docs.racket-lang.org/reference/ivaraccess.html)

Inspected: send and dynamic-send public-method lookup by runtime symbol and missing-method failure.

Limits: Racket 9.3-labelled rolling documentation; selected sections, no runtime or release-wide qualification.

## Source D137

[Pie typed TODO feedback](https://docs.racket-lang.org/pie/index.html)

Inspected: Using Pie/DrRacket feedback and TODO placeholder entry.

Limits: External #lang pie dependent-type language, not base Racket or a Typed Racket hole guarantee.

## Source D138

[Pie TODO checker implementation](https://github.com/the-little-typer/pie/blob/master/typechecker.rkt)

Inspected: pie-info-hook TODO payload includes serialized context and expected Core type; TODO checking sends that information and constructs the annotated placeholder.

Limits: Rolling master source inspection only; no compiler execution or all-hole program execution guarantee.

## Source D139

[Filesystem operations and events](https://docs.racket-lang.org/reference/Filesystem.html)

Inspected: rename-file-or-directory; directory-list/fold-files; make-temporary-file; call-with-atomic-output-file; filesystem-change-evt/cancel.

Limits: Racket 9.3-labelled rolling base/file utilities; OS-specific, not crash durability.

## Source D140

[Path manipulation](https://docs.racket-lang.org/reference/Manipulating_Paths.html)

Inspected: build-path and simplify-path lexical/filesystem modes.

Limits: Rolling Racket Reference; target path convention matters.

## Source D141

[Processes](https://docs.racket-lang.org/reference/subprocess.html)

Inspected: subprocess, wait/status/kill, pipe capacity, explicit port close and custodian/groups.

Limits: Rolling Racket base/system; Unix/macOS and Windows differ.

## Source D142

[Port buffering](https://docs.racket-lang.org/reference/port-buffers.html)

Inspected: Input read-ahead, output buffering, flush and close.

Limits: Rolling Racket Reference; flush is not durability.

## Source D143

[Partial byte input](https://docs.racket-lang.org/reference/Byte_and_String_Input.html)

Inspected: read-bytes-avail!/*/enable-break and deferred errors.

Limits: Rolling Racket Reference.

## Source D144

[Partial byte output](https://docs.racket-lang.org/reference/Byte_and_String_Output.html)

Inspected: write-bytes-avail/*/enable-break count, blocking and deferred errors.

Limits: Rolling Racket Reference.

## Source D145

[Command-line parsing](https://docs.racket-lang.org/reference/Command-Line_Parsing.html)

Inspected: command-line flag groups, help, #:args arity and parse-command-line handlers.

Limits: Rolling racket/cmdline; subcommand policy is application-level.

## Source D146

[TCP](https://docs.racket-lang.org/reference/tcp.html)

Inspected: tcp-connect/listen/accept/close, buffer modes, two-port shutdown and break variants.

Limits: Rolling base; platform address selection and shutdown limits.

## Source D147

[UDP](https://docs.racket-lang.org/reference/udp.html)

Inspected: udp-receive! truncation/address results, nonblocking/events, buffer size and close.

Limits: Rolling base; loss/reordering remain transport facts.

## Source D148

[DNS](https://docs.racket-lang.org/net/dns.html)

Inspected: dns-get-address ipv6/error, recursive lookup and dns-find-nameserver.

Limits: Rolling net-lib; reviewed API does not establish caching/cancellation bounds.

## Source D149

[URL syntax](https://docs.racket-lang.org/net/url.html)

Inspected: URL representation, string->url/url->string and combine-url/relative.

Limits: Rolling net/url-string; parsing is not destination authorization.

## Source D150

[OpenSSL TLS wrapper](https://docs.racket-lang.org/openssl/index.html)

Inspected: ssl-connect insecure auto default; secure context, trust sources, hostname verification and availability.

Limits: Rolling Racket wrapper; installed OpenSSL/trust/protocol policy separately qualified.

## Source D151

[http-easy client](https://docs.racket-lang.org/http-easy/)

Inspected: Guide streaming/cookie construction; session-request/auth/redirects, response-close/drain, pool and timeout contracts.

Limits: Third-party http-easy-lib rolling manual with 0.11 additions; 9.3 label is documentation host, not package version.

## Source D152

[Web servlet runner](https://docs.racket-lang.org/web-server/run.html)

Inspected: serve/servlet routing, listen address, connection-close and safety-limits passthrough.

Limits: Racket web-server-lib distribution component; rolling manual, production configuration separate.

## Source D153

[HTTP cookies](https://docs.racket-lang.org/cookies/index.html)

Inspected: extract-cookies, cookie-header, cookie-jar interface and list-cookie-jar domain/path/expiry behavior.

Limits: Rolling net/cookies; list storage is not persistent storage or browser policy qualification.

## Source D154

[WebSocket RFC6455 provider](https://docs.racket-lang.org/rfc6455/index.html)

Inspected: Client/server examples, ws-send!/recv/recv-stream/close, fragment size and idle timeout; compatibility warning.

Limits: External rfc6455 legacy compatibility API; version 2.0.0 changes distinguished, not universal message cap.

## Source D155

[Server safety limits](https://docs.racket-lang.org/web-server-internal/dispatch-server-unit.html)

Inspected: make-safety-limits: request, header, multipart, concurrency and response bounds; override/unlimited distinction.

Limits: Rolling web-server-lib; limits added in 1.6, not universal deployment hardening.

## Source D156

[JSON codec](https://docs.racket-lang.org/json/index.html)

Inspected: jsexpr? domains; read-json one-value/EOF/error/surrogate policy and write-json.

Limits: Rolling json library; parser is not a configuration schema or resource budget.

## Source D157

[CSV reader 3:5](https://docs.racket-lang.org/csv-reading/index.html)

Inspected: Reader specs, quote doubling/newline policies and make-csv-reader row/EOF behavior.

Limits: Third-party 3:5 manual; exhaustive malformed-input behavior not established.

## Source D158

[CSV writer](https://docs.racket-lang.org/csv-writing/index.html)

Inspected: display-table, unequal row lengths, printing parameters and quote escaping/type errors.

Limits: Rolling third-party documentation; textual conversion loses original value types.

## Source D159

[XML reader/writer](https://docs.racket-lang.org/xml/index.html)

Inspected: Introduction limitations; read-xml/read-xml/document and write/display-xml.

Limits: No DTD validation or user-defined entity expansion; not a schema/resource-proof API.

## Source D160

[TOML codec](https://docs.racket-lang.org/toml/index.html)

Inspected: parse-toml errors and Gregor value mapping; tomlexpr->string unstable formatting.

Limits: Rolling toml-lib documentation; package version not inferred from Racket doc-host label.

## Source D161

[TOML upstream format scope](https://github.com/toml-racket/toml-racket)

Inspected: README TOML v1.0.0 declaration and parse/generate examples.

Limits: Rolling upstream; test-compliance statement is author documentation, not an executed test here.

## Source D162

[Gzip/deflate output](https://docs.racket-lang.org/file/gzip.html)

Inspected: gzip-through-ports and deflate, compression level and returned counts/CRC.

Limits: Distribution file library; byte counting is not an expansion budget.

## Source D163

[Gzip/deflate input](https://docs.racket-lang.org/file/gunzip.html)

Inspected: gunzip filename filter/overwrite behavior; gunzip-through-ports/inflate errors.

Limits: Untrusted archive names and total decompressed size need application policy.

## Source D164

[TAR extraction](https://docs.racket-lang.org/file/untar.html)

Inspected: Destination, strip-count, path/link guards, permissive mode, filter and entry handler.

Limits: Lexical guards do not establish race-free filesystem confinement or total output limits.

## Source D165

[ZIP extraction](https://docs.racket-lang.org/file/unzip.html)

Inspected: make-filesystem-entry-reader path/link checks, exists policy and permissive override.

Limits: Distribution file library; no universal extraction quota inferred.

## Source D166

[Database connections](https://docs.racket-lang.org/db/connect.html)

Inspected: Wire versus FFI backends; sqlite3-connect modes, retry policy, use-place and native availability; ODBC DSN.

Limits: Rolling db library; external engines/drivers and actual native versions remain deployment inputs.

## Source D167

[Database queries/transactions](https://docs.racket-lang.org/db/query-api.html)

Inspected: Query interface and call-with-transaction commit/rollback/rethrow, isolation and nesting.

Limits: Provider SQL/isolation support and cancellation are not uniform.

## Source D168

[Wall and monotonic time](https://docs.racket-lang.org/reference/time.html)

Inspected: current-seconds/milliseconds, monotonic milliseconds and seconds->date local/UTC.

Limits: Monotonic API since base 8.1.0.4; same-process epoch, no suspension/cross-process qualification.

## Source D169

[Gregor civil-time ambiguity](https://docs.racket-lang.org/gregor/timezone.html)

Inspected: moment gap/overlap construction and offset resolvers, raise default versus date-arithmetic retain.

Limits: Third-party rolling Gregor; explicit resolution policy, not one universal default.

## Source D170

[TZInfo data source](https://docs.racket-lang.org/tzinfo/index.html)

Inspected: IANA system zoneinfo versus installed tzdata precedence and Windows dependency.

Limits: Actual IANA dataset version depends on deployment and is not inferred from package docs.

## Source D171

[Crypto providers](https://docs.racket-lang.org/crypto/factory.html)

Inspected: Factory selection, unavailable algorithm/library behavior; OpenSSL >=3.0 in crypto-lib 2.0, GCrypt/Nettle/Sodium scope.

Limits: Third-party wrapper over native providers; no maintained-installed-version or security certification claim.

## Source D172

[Crypto operation construction](https://docs.racket-lang.org/crypto/intro.html)

Inspected: Explicit libcrypto factory, AES-GCM authentication failure and incremental digest examples.

Limits: Low-level cryptographic capability, not turnkey security or endorsement of example key sizes.

## Source D173

[Crypto digests](https://docs.racket-lang.org/crypto/digest.html)

Inspected: Digest versus HMAC, available digest names and get-digest failure.

Limits: Provider-dependent algorithms; ordinary hashes are not authentication/password derivation.

## Source D174

[Configuration parameters](https://docs.racket-lang.org/config/index.html)

Inspected: read-config, required fields, defaults, repeated values and unevaluated data/environment substitution.

Limits: Third-party config; presence validation exists, general typed-schema checking not documented here.

## Source D175

[Logging records](https://docs.racket-lang.org/reference/logging.html)

Inspected: log-message, topic/level filters, four-field receiver event and logging interception.

Limits: Base logging is not a durable exporter or a bound on queued event memory.

## Source D176

[DogStatsD metrics](https://docs.racket-lang.org/dogstatsd/index.html)

Inspected: UDP setup, counter/gauge/histogram with tags/sample rates and make-buffered example retaining tail.

Limits: Third-party rolling client; external agent aggregates/exports, no delivery/cardinality bound asserted.

## Source D177

[Racket release announcements v8.18-v9.3](https://blog.racket-lang.org/)

Inspected: Release summaries: v9.2 match now checks that repeated pattern variables under ... match equal values (may break code); v9.1 struct inspector flag and exn-classify-errno; v9.0 parallel threads; v8.18 no BC bundles.

Limits: Announcement summaries; semantics checked against reference pages where cited.
