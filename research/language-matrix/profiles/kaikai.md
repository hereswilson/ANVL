# Kaikai research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/kaikai.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-12-14 UTC. Scope: Official site and rolling repository read 2026-10-05; GitHub browser pages displayed release commit f7f69c01b01c00defdc4dac1410eda0531316603 (v0.130.0). The authoring study itself is dated April 26 and May 2, 2026; not a current-version rerun. 2026-10-12 check: repository VERSION now reads 0.141.0 (Hanga Roa edition, explicitly unstable before the Orongo edition) and the main branch page shows a single commit, so the earlier pin may no longer be browsable; re-read S1, S2, S4 and S5 and read the companion book source (chapters 1-9, 11-16 and appendix D, validated against 0.139.6) as S6-S23. At that checkpoint: the repository reference docs (design.md, effects.md, structured-concurrency.md) and the kaikai-lang.org book pages could not be fetched (HTTP 429), so classifications rest on the book, which calls itself a reading book rather than a reference, plus README/homepage; S3 was not re-read. No execution. Targeted recheck 2026-12-14 UTC: 0.207.0 (daba499b6bfc8df8d7e5eca8424a5d60c9ca6247), S24-S38. These pinned sources supersede older claims only on the specified boundaries; no execution. Documentary completion (same pin and date): S39-S52 replace the earlier short-circuit, text, list, region, actor, JSON and HTTP boundaries. Other book-era statements retain their original scope.

[Source record](../records/kaikai.json)

## Design

Combines effects, isolated tasks and optimized counting with human/agent tooling. These are shared prior-art mechanisms, not automatically unique inventions [S1](#source-s1), [S5](#source-s5).

## Implementation

Stage 2 boots from an earlier compiler or frozen C seed. LLVM is conditional; a C fallback is not an independent LLVM run. Both backends can inherit the same front-end error [S24](#source-s24), [S33](#source-s33), [S34](#source-s34).

## Strengths

Hole reports distinguish unavailable effects and unknown versus covered patterns. Nursery documentation identifies which handlers do not cross a spawn [S26](#source-s26), [S30](#source-s30). The ownership pass treats a read behind a Boolean condition as optional, not as proof the reference is always consumed [S39](#source-s39), [S40](#source-s40).

## Tradeoffs

Counting can add churn/retention, isolation can copy payloads, cooperative cancellation depends on yield points, and effect composition adds checker/diagnostic cost. None is a cost-free substitute for ownership or tracing [S1](#source-s1), [S3](#source-s3).

## Worked boundary

Proposed checks: hole candidate fits the type but not the task; private name leaks; cancellation meets a non-yielding worker; a handle crosses a sibling nursery through an opaque helper. Distinguish warnings from rejected programs and stop requests from joined completion [S2](#source-s2), [S3](#source-s3). A payload used only on the right of false and … is still owed one release. The fixture checks output and a leak threshold, not exact balance [S39](#source-s39), [S40](#source-s40), [S41](#source-s41).

## Alternatives

Reuse Koka/Perceus, actor and structured-concurrency evidence before new trials. Compare plain-text diagnostics and established ANVL context with a local-first expandable view; retain mandatory build rejection of unfinished holes [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## ANVL implications

research/languages/kaikai.md routes text traversal to B2/B10, branch cleanup and task boundaries to B5/B6/B10, redirect authority to B7, repairs to B3/B8/P01 and bootstrap parity to B9/B10. No new semantics or LOG005 blocker [S26](#source-s26), [S30](#source-s30), [S34](#source-s34), [S39](#source-s39), [S43](#source-s43), [S48](#source-s48).

## Experiment

At an authorized consumer, compare equivalent correct-change tasks with independently graded tests, matched model/docs/budgets and recorded tool use; measure all tokens/time/repairs. For concurrency compare event/cleanup traces, copy/RC costs and latency tails, not just success counts [S2](#source-s2), [S3](#source-s3), [S4](#source-s4). For mixed-width text compare repeated scalar lookup with a forward scan; count bytes visited, temporary memory and logical charges separately [S43](#source-s43).

## AI native considerations

The two historical comparisons did not support a JSON-tooling productivity advantage on their tested slices. Runtime diagnostic tools and source inspection confounded outcomes. Preserve that contrary evidence; an untested slice remains untested [S4](#source-s4).

## Open questions

Still unresolved: arbitrary strong cycles, full emitted-backend agreement, restart implementation, retained callback lifetimes, candidate correctness and cancellation cleanup. No compiler run, new agent trial or cross-backend qualification [S26](#source-s26), [S28](#source-s28), [S30](#source-s30), [S31](#source-s31), [S39](#source-s39), [S41](#source-s41), [S42](#source-s42), [S45](#source-s45).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Immutable let with inferred or annotated types, var cells written with :=, inner-scope shadowing (same-scope rebinding is an error), if expressions and fn declarations whose block value is the result; there is no return keyword. The compiler accounts for and/or skipping their right operand, including the lifetime of a payload read only there. | [S8](#source-s8), [S9](#source-s9), [S12](#source-s12), [S35](#source-s35), [S37](#source-s37), [S39](#source-s39), [S40](#source-s40), [S41](#source-s41) |
| [F02](../features/f02.md) | partial | No for or while statement: iteration is recursion with a documented tail-call guarantee, stdlib while/list.foreach functions and pipelines over lists/ranges; break/continue are not documented. | [S7](#source-s7), [S12](#source-s12) |
| [F03](../features/f03.md) | language | Nominal records with spread update, 2-4 element tuples, sum types with payload and payload-free constructors, unions of named types, match with literal/constructor/record/list/nested patterns and guards, and exhaustiveness enforced as a compile error. | [S8](#source-s8), [S10](#source-s10), [S11](#source-s11) |
| [F04](../features/f04.md) | language | Immutable linked lists with literal/spread syntax and lazy ranges; library copy-on-write Vec with buffer-sharing slices, mutable Array, HashMap and HashSet under the Mutable effect, and AVL-ordered Map. List indexing is O(n) via list.nth returning Option; inspected Vec get/set helpers trap on invalid indices. List sorting uses a stable merge; index_of scans forward. | [S10](#source-s10), [S15](#source-s15), [S38](#source-s38), [S44](#source-s44) |
| [F05](../features/f05.md) | partial | Unicode String and distinct Char with interpolation. In 0.207.0 slice clamps byte endpoints but panics inside a multibyte character; byte_slice returns Option, char_slice counts codepoints. Integer radix parsing is explicit. Graphemes and normalization unassessed. | [S9](#source-s9), [S10](#source-s10), [S43](#source-s43) |
| [F06](../features/f06.md) | language | Signed 64-bit Int, IEEE double Real, fixed-width Int32/UInt32/UInt64/Int128 (Int32 wraps), opt-in BigInt/Decimal/DecimalBig/Rational, explicit conversions and truncating division; the 0.207.0 runtime wraps Int addition, subtraction and multiplication but traps MIN / -1 and MIN % -1. Units of measure are erased type labels. | [S5](#source-s5), [S7](#source-s7), [S9](#source-s9), [S37](#source-s37), [S52](#source-s52) |
| [F07](../features/f07.md) | language | First-class lambdas, closures that keep captured values when returned, function types, trailing lambdas, and handler resume as a one-shot continuation value (0.207.0 design and effects reference supersede S17 on multi-shot). Mutable-capture rules and partial application are not described. | [S12](#source-s12), [S17](#source-s17), [S29](#source-s29), [S35](#source-s35) |
| [F08](../features/f08.md) | language | Pipelines desugar to eager list.map/flat_map/filter; lazy Stream with forcing sinks; effect-based generators; list.foldl/reduce. | [S12](#source-s12), [S17](#source-s17) |
| [F09](../features/f09.md) | partial | Multi-clause functions with case/when guards and tuples for several results; named, default and variadic parameters are not described. | [S10](#source-s10), [S12](#source-s12) |
| [F10](../features/f10.md) | partial | Records with priv fields and module-private declarations, immutable by default with copy-on-write Vec; kaikai has no classes. | [S10](#source-s10), [S14](#source-s14), [S16](#source-s16) |
| [F11](../features/f11.md) | partial | Operators map to protocols (== Eq, < Ord, + Add, ++ Concat); method-call syntax supplies the receiver implicitly as the first argument (UFCS, ch06). Overloading rules are not described. | [S12](#source-s12), [S15](#source-s15) |
| [F12](../features/f12.md) | language | Protocols with impl ... for, single dispatch on Self resolved statically, [T: P + Q] bounds, one impl per (protocol, type) pair with an orphan rule, and derive for Show/Eq/Ord/Hash/Serialize; default methods explicitly excluded, laws not assessed. | [S15](#source-s15), [S36](#source-s36) |
| [F13](../features/f13.md) | partial | Protocol dispatch is static and monomorphized; union type-test arms narrow to a member type at run time. Dynamic dispatch and dynamic loading are not described. | [S11](#source-s11), [S15](#source-s15) |
| [F14](../features/f14.md) | absent | kaikai has no classes, so implementation inheritance (and contract inheritance) does not exist; reuse is through protocols, records and functions. | [S16](#source-s16), [S15](#source-s15) |
| [F15](../features/f15.md) | language | Bracketed type parameters on functions and types (Option[a], Result[a, e]), protocol bounds and monomorphized generic calls; let types are inferred while parameter types are mandatory. Bounds do not propagate to callees. | [S8](#source-s8), [S9](#source-s9), [S12](#source-s12), [S15](#source-s15) |
| [F16](../features/f16.md) | language | Nominal records (identical fields stay distinct), unions of named types with implicit upcast, Option instead of null, and type-test narrowing patterns (flow-sensitive narrowing is not described). | [S8](#source-s8), [S10](#source-s10), [S11](#source-s11) |
| [F17](../features/f17.md) | partial | Refinement types (Int where self >= 0) checked statically for literals and at run time elsewhere; units/currencies as erased type labels; higher-kinded protocol parameters do not parse. Dependent types are not described. | [S5](#source-s5), [S15](#source-s15), [S16](#source-s16), [S52](#source-s52) |
| [F18](../features/f18.md) | language | One file per module, import with selective and aliased forms, pub exports with private default, priv record fields, and contested bare names rejected until qualified. | [S10](#source-s10), [S14](#source-s14) |
| [F19](../features/f19.md) | partial | No borrow checker or lifetime annotations: records/lists/strings are immutable, Vec is copy-on-write, Array/Ref mutation is visible through aliases under Mutable, fibers share no pointers, and opt-in region blocks free an arena wholesale. The arena skips ordinary per-value counting but accounts for the group at release. | [S5](#source-s5), [S10](#source-s10), [S18](#source-s18), [S41](#source-s41), [S42](#source-s42) |
| [F20](../features/f20.md) | language | Handler finally clauses run on normal return, abandoned resume and cooperative cancellation, not panic. As of 0.207.0 an opaque C handle can register a destructor at last reference; otherwise the driver must free the C resource. | [S17](#source-s17), [S18](#source-s18), [S21](#source-s21), [S25](#source-s25), [S31](#source-s31) |
| [F21](../features/f21.md) | language | Perceus counts references, accounts for skipped reads and can reuse unique storage. The book describes no tracing GC. Region teardown is distinct; general strong-cycle reclamation is unresolved. | [S1](#source-s1), [S5](#source-s5), [S18](#source-s18), [S39](#source-s39), [S41](#source-s41), [S42](#source-s42) |
| [F22](../features/f22.md) | language | The Ffi effect marks C imports. In 0.207.0 callbacks accept exported top-level extern functions, not closures. Opaque handles may declare drop; struct pointers are copied. Unions, bitfields and variadics remain unsupported. | [S21](#source-s21), [S22](#source-s22), [S25](#source-s25), [S31](#source-s31) |
| [F23](../features/f23.md) | language | Option and Result sums with postfix ! propagating None/Err through the return type; 'invisible exceptions' do not exist (non-local control uses effects); panic, failed contracts and reached holes abort the process. | [S8](#source-s8), [S16](#source-s16), [S17](#source-s17), [S20](#source-s20) |
| [F24](../features/f24.md) | language | Checked pure and closed rows plus explicit effect variables, handlers with one-shot resume, second-class named capabilities that cannot escape their handle, and requires/ensures plus refinement types checked by an interval evaluator with runtime asserts kept in release builds. | [S1](#source-s1), [S16](#source-s16), [S17](#source-s17), [S29](#source-s29) |
| [F25](../features/f25.md) | language | Fibers through the Spawn effect, nurseries that join every child, cooperative cancellation at explicit yield points, select and actor receive_timeout; no async/await or Future, and no built-in timeout for arbitrary work. Opaque brand flows may only warn; parent Clock handlers do not transfer to children [S30]. A full bounded mailbox can suspend a sender or silently drop a message. | [S3](#source-s3), [S18](#source-s18), [S19](#source-s19), [S30](#source-s30), [S46](#source-s46), [S47](#source-s47) |
| [F26](../features/f26.md) | language | M:N work-stealing scheduler over per-fiber heaps with physical copies across threads per S30 (do not infer zero-copy from S18), stdlib actors with typed mailboxes; races are author-stated to be prevented by construction because fibers share no memory. Channels are not described. | [S18](#source-s18), [S19](#source-s19), [S30](#source-s30), [S46](#source-s46), [S47](#source-s47) |
| [F27](../features/f27.md) | partial | Actor links, monitors and trap-exit support user supervision. The design assigns configured restart trees to ahu, not the mailbox. Its implementation, restart limits and durability remain unverified. | [S19](#source-s19), [S45](#source-s45), [S46](#source-s46) |
| [F28](../features/f28.md) | partial | Record derivation includes Show/Eq/Ord/Hash/Serialize. In 0.207.0 Json derivation also covers tagged sums. Editions use kai migrate AST rewriting. General macros and compile-time evaluation unassessed. | [S7](#source-s7), [S15](#source-s15), [S21](#source-s21), [S45](#source-s45), [S51](#source-s51) |
| [F29](../features/f29.md) | partial | Expression holes expose local scope and separate fitting candidates from those needing effects. Pattern holes report one witness against preceding arms. Unfinished builds warn and panic if reached unless strict mode is enabled. Reflection not assessed. | [S2](#source-s2), [S20](#source-s20), [S26](#source-s26), [S27](#source-s27) |
| [F30](../features/f30.md) | library | Standard effects include files, processes, sockets, DNS, clocks and randomness. Libraries include JSON, URI references and plaintext HTTP/1.1 over NetTcp with optional redirect following and minimal server helpers. A Cancel annotation does not interrupt a blocking receive. | [S14](#source-s14), [S22](#source-s22), [S45](#source-s45), [S48](#source-s48), [S49](#source-s49), [S50](#source-s50), [S51](#source-s51) |
| [F31](../features/f31.md) | tooling | 0.207.0 README and package reference agree on Git support, resolving the S1/S14 conflict. kai.lock pins Git SHAs, not local paths. Ref comparison is lexical, not semantic. No central registry or shared-lock workspace. | [S1](#source-s1), [S14](#source-s14), [S21](#source-s21), [S32](#source-s32), [S33](#source-s33) |
| [F32](../features/f32.md) | tooling | kai test/check/bench/mutate, canonical kai fmt with configurable width, opt-in kai lint, kai lsp (hover, goto, completion, signature help, diagnostics), --diags-json/--effects-json/--holes-json and DWARF debug builds; no overall quality qualification. | [S1](#source-s1), [S2](#source-s2), [S13](#source-s13), [S21](#source-s21) |
| [F33](../features/f33.md) | tooling | In-process LLVM when available; C backend via cc, including fallback. Stage 2 can bootstrap from a previous release or offline C seed. No parity, binary dependency or portability verification. | [S1](#source-s1), [S21](#source-s21), [S33](#source-s33), [S34](#source-s34) |
| [F34](../features/f34.md) | partial | Local-first context with optional expansion and shallow, effect-aware suggestions; schema validation is not task validation. Two historical comparisons remain negative or null, not current-version productivity evidence. | [S2](#source-s2), [S4](#source-s4), [S20](#source-s20), [S26](#source-s26), [S27](#source-s27), [S28](#source-s28) |

## Source S1

[Kaikai project overview](https://github.com/kaikailang-org/kaikai)

Inspected: README design, self-host/bootstrap and native/C backend claims, toolchain and instability statement.

Limits: Author-reported landed state, not independently built or qualified. Some lower README sections retain older status; no full consistency audit. Re-read 2026-10-12: VERSION 0.141.0, Hanga Roa edition unstable until Orongo, native LLVM default plus C backend, kai init/install/add/fmt/lsp/doc commands; the page showed one commit on main.

## Source S2

[Kaikai typed holes](https://github.com/kaikailang-org/kaikai/blob/main/docs/typed-holes.md)

Inspected: Full document: expected types, reachable local context, optional full scope, bounded candidates, JSON schema, pattern holes and strict-holes behavior.

Limits: No compiler run. Local-first context is not a hard byte/token bound or proof of candidate intent. Build-default runtime panic differs from ANVL's build rejection. Re-read 2026-10-12: landed in m10; default warning plus runtime panic, --strict-holes fails the build.

## Source S3

[Kaikai structured concurrency](https://github.com/kaikailang-org/kaikai/blob/main/docs/structured-concurrency.md)

Inspected: Full document: nurseries, effect crossing, joining, cancellation, handle-brand checking limits, scheduler and copying, non-goals and non-typechecking sketches.

Limits: Author-described runtime/compiler behavior only. Opaque brand flows may warn; some race/timeout wrappers are documented as non-typechecking. No full isolation proof or scheduler/cancellation measurements. Not re-read 2026-10-12 (fetch refused, HTTP 429); book chapter 13 (S18) covers the same mechanisms.

## Source S4

[Kaikai LLM authorship baseline and experiments](https://github.com/kaikailang-org/kaikai/blob/main/docs/llm-authorship-baseline.md)

Inspected: Full baseline and May 2 addendum: two small JSON-versus-text comparisons, instrumentation gaps and negative/null direction.

Limits: Historical author-reported, small/confounded comparisons; not independently reproduced or a general verdict against JSON. Git timestamps and lines/min are not reliable task productivity. Re-read 2026-10-12: baseline 2026-04-26 and two n=1 A/B experiments 2026-05-02 with null/negative direction and stated self-report/instrumentation confounds.

## Source S5

[Kaikai official introduction](https://kaikai-lang.org/)

Inspected: Effects, Perceus/isolated-fiber positioning, units/regions/contracts and pipe-family overview.

Limits: Homepage claims only. No unit/refinement solver, region implementation or pipeline allocation audit. Re-read 2026-10-12: effects with resume, pipes, refinements, units, regions, contracts, holes, Perceus and fibers still described; JSON flags --holes-json/--diags-json/--effects-json listed.

## Source S6

[kaikai-book repository](https://github.com/kaikailang-org/kaikai-book)

Inspected: README: Markdown source of 'Effective Programming with kaikai', English chapters/ and Spanish capitulos/, validated against the Hanga Roa edition, currently kaikai 0.139.6, written chapter by chapter.

Limits: Companion book, not the language reference; licence not yet defined; read 2026-10-12.

## Source S7

[kaikai book ch. 1: A Tour of kaikai](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch01-tour.md)

Inspected: Recursion as the basis of iteration with mandatory tail calls, stdlib while function, effects/handlers, fibers, contracts, refinements, units, inline tests, derive, holes and kai.toml/kai.lock overview.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S8

[kaikai book ch. 2: Thinking in kaikai](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch02-thinking-in-kaikai.md)

Inspected: Option and Result definitions, postfix ! propagation, no invisible exceptions, immutable let, var cells with := as State sugar, exhaustiveness, effect discipline.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S9

[kaikai book ch. 3: Basic types and expressions](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch03-basic-types.md)

Inspected: let/var bindings and scope rules, Int (signed 64-bit), Real (IEEE double), fixed-width Int32/UInt32/UInt64/Int128, opt-in BigInt/Decimal/DecimalBig/Rational, explicit conversions, String/Char, #{} interpolation, if expressions, and/or/not, no return keyword.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S10

[kaikai book ch. 4: Compound types](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch04-compound-types.md)

Inspected: Nominal immutable records with spread update and priv fields, 2-4 element tuples, immutable linked lists and lazy ranges, copy-on-write Vec with shared slices, mutable Array/HashMap/HashSet under Mutable, AVL Map, codepoint/byte string slicing.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S11

[kaikai book ch. 5: Sum types, unions and match](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch05-sum-types.md)

Inspected: Sum types with payload and payload-free constructors, unions of named types with implicit upcast, match patterns, guards, compile-error exhaustiveness and unreachable arms, type-test narrowing arms, recursive types.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S12

[kaikai book ch. 6: Functions and pipelines](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch06-functions-pipelines.md)

Inspected: fn declarations and multi-clause case/when, lambdas and placeholders, closures, function types, trailing lambdas, |> / | / || / |? pipelines, lazy Stream, tail-call guarantee and its mutual-recursion limits, bracketed type parameters, list functions.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S13

[kaikai book ch. 7: Tests, properties and benchmarks](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch07-tests.md)

Inspected: test blocks and assert, discovery, check properties over generated inputs, NDJSON output, bench blocks, kai mutate.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S14

[kaikai book ch. 8: Modules, imports and organization](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch08-modules.md)

Inspected: One file per module, import forms, pub/private defaults, kai.toml manifest, git/path dependencies, kai.lock commit pinning, SHA-keyed cache, minimum-version selection, editions, implicit core modules.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S15

[kaikai book ch. 9: Protocols](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch09-protocols.md)

Inspected: protocol and impl ... for, single static dispatch with monomorphization, [T: P + Q] bounds, one impl per pair and orphan rule, derive for five stdlib protocols and Json, operator protocols, no higher-kinded protocol parameters.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S16

[kaikai book ch. 11: Contracts and refinement types](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch11-contracts.md)

Inspected: requires/ensures with an interval evaluator plus runtime asserts kept in release builds, refinement types checked at the type boundary, panic on violation, no SMT solver, no classes.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S17

[kaikai book ch. 12: Algebraic effects](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch12-algebraic-effects.md)

Inspected: effect declarations and rows, handle/with, tail and non-tail one-shot resume with multi-shot separate, generators, finally/initially handler clauses, Mutable/Array/Ref, second-class named capabilities, $extern_handler, closed row aliases.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S18

[kaikai book ch. 13: Concurrency and memory](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch13-concurrency.md)

Inspected: Fibers via the Spawn effect, nurseries, cooperative cancellation at yield points, select, per-fiber heaps with copying or Perceus moves, M:N work-stealing scheduler, Perceus counting and reuse, regions, no async/await.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S19

[kaikai book ch. 14: Actors](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch14-actors.md)

Inspected: Actor[Msg] stdlib layer, typed bounded or unbounded mailboxes with overflow policies, send/receive/receive_timeout, links, monitors, trap-exit, user-written supervision.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S20

[kaikai book ch. 15: Holes and AI agents](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch15-holes-ai.md)

Inspected: ?/?name holes, report fields and --holes-json schema, runtime panic on reaching a hole, todo!, agent workflow guidance, no measured evaluation.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S21

[kaikai book ch. 16: Tooling](https://github.com/kaikailang-org/kaikai-book/blob/main/chapters/ch16-tooling.md)

Inspected: kai run/build/typecheck/test/check/bench/mutate/fmt/lint/lsp/info/doc and package commands, --diags-json/--effects-json, editions, native LLVM and C backends, essentially static binaries, caches, LSP features, section 16.12 extern "C" and the Ffi effect.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S22

[kaikai book appendix D: stdlib effect catalog](https://github.com/kaikailang-org/kaikai-book/blob/main/appendices/apD-effects.md)

Inspected: Stdout/Stdin/Env/File/Log/Trace/Clock/Random/SecureRandom/NetTcp/NetUnix/NetUdp/NetDns/Process/Signal/State/Mutable/ReadFault/Cancel/Spawn/Actor/Link/Monitor/Ffi effects and stated limits.

Limits: Book source (living draft, validated against kaikai 0.139.6, Hanga Roa edition) read 2026-10-12 through the raw GitHub mirror with a summarizing fetch; examples not executed; the book is 'a reading book, not a reference manual'.

## Source S23

[kaikai VERSION file](https://github.com/kaikailang-org/kaikai/blob/main/VERSION)

Inspected: Reads 0.141.0 on 2026-10-12.

Limits: Version string only; no release notes or tag inspected.

## Source S24

[Kaikai 0.207.0: Version file](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/VERSION)

Inspected: Reads 0.207.0 in snapshot daba499.

Limits: Not a release binary or evidence of parity.

## Source S25

[Kaikai 0.207.0: 0.207.0 release notes](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/CHANGELOG.md)

Inspected: Dec 13: opaque destructors, exported callbacks and releasing a finished fiber’s closure before waking awaiters.

Limits: Author report, not measured timing or verified fix.

## Source S26

[Kaikai 0.207.0: Hole reporting and candidate rules](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/typed-holes.md)

Inspected: Effect-aware suggestions, scope expansion, named holes, strict mode and one preceding-arm witness for pattern holes.

Limits: An open row admits any effect; not task correctness or authority. Example JSON omits remaining.

## Source S27

[Kaikai 0.207.0: Hole report validator](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/scripts/validate_holes_json.py)

Inspected: Checks mandatory keys including remaining and constraints on missing-effect entries.

Limits: Shape and selected constraints, not proof that candidates fit or witnesses are reachable.

## Source S28

[Kaikai 0.207.0: Historical authoring comparisons](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/llm-authorship-baseline.md)

Inspected: April/May 2026 results still report negative/null direction with tool-use and instrumentation limitations.

Limits: Not a trial on 0.207.0.

## Source S29

[Kaikai 0.207.0: Effect rows and resumption](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/effects.md)

Inspected: Open, closed and pure rows, callback generalization, one-shot continuations and limits on polymorphism.

Limits: Contradicts older book on multi-shot resume. No solver audit.

## Source S30

[Kaikai 0.207.0: Nurseries and child effects](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/structured-concurrency.md)

Inspected: Fresh child evidence, runtime suppliers, brand diagnostics and physical copying between threads.

Limits: Opaque flows can warn only. No race or performance proof.

## Source S31

[Kaikai 0.207.0: FFI status and ownership](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/ffi.md)

Inspected: Top-level C exports, optional opaque drop and copied struct pointers.

Limits: No closure callbacks or guarantee of cleanup on abort.

## Source S32

[Kaikai 0.207.0: Package resolver and lock format](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/packages.md)

Inspected: Git and local sources, lexicographic maximum ref, cache layout, deferred workspace and integrity checks.

Limits: No resolver execution or cache tampering trial.

## Source S33

[Kaikai 0.207.0: Compiler and package overview](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/README.md)

Inspected: LLVM when available, C fallback and Git package workflow.

Limits: Not parity, portability or reliable build evidence.

## Source S34

[Kaikai 0.207.0: Bootstrap and rebuild paths](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/build-system.md)

Inspected: Stage 2 from release compiler or frozen C seed.

Limits: Neither path rebuilt here.

## Source S35

[Kaikai 0.207.0: Design and resolved syntax choices](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/design.md)

Inspected: Immutable let versus var mutation, local array masking and one-shot resume.

Limits: Design, not full implementation audit.

## Source S36

[Kaikai 0.207.0: Protocol declarations](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/protocols.md)

Inspected: An operation has no body and every implementation provides every operation.

Limits: Not a review of law checking.

## Source S37

[Kaikai 0.207.0: Integer operators and truthiness](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/runtime/core_ops_io.h)

Inspected: Boxed Int operations use unsigned arithmetic for wrap and trap selected division failures. Comments describe short-circuit lowering.

Limits: Does not establish behavior of every emitted backend or optimization.

## Source S38

[Kaikai 0.207.0: Runtime vector index checks](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/runtime/perceus_vec.h)

Inspected: kai_vec_get_impl and writes call kai_vec_bounds; kai_fixed_vec_idx checks dynamic indices against fixed length.

Limits: Not an audit of fused or unchecked lowerings.

## Source S39

[Kaikai 0.207.0: Skipped-edge release](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/compiler/perceus_payer.kai)

Inspected: pbl_plant_sc and pbl_sc_paid place a drop on the branch that does not evaluate the read, preserving the RHS position.

Limits: A compiler rewrite, not proof of every emitted path.

## Source S40

[Kaikai 0.207.0: Match payload regression](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/examples/perceus/short_circuit_read_2146.kai)

Inspected: and_cond, or_arg, nested guards, fall-through and recursion where a read may never execute.

Limits: Fixture inspected, not executed.

## Source S41

[Kaikai 0.207.0: Regression harness](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/Makefile)

Inspected: test-perceus-arm-branch-read builds C, compares stdout and requires leaked < 100 with one worker. test-region-1123 checks allocation routing.

Limits: The leak threshold permits a small residual; neither exact accounting nor native parity follows.

## Source S42

[Kaikai 0.207.0: Region runtime](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/runtime/heap.h)

Inspected: Arena-allocated values carry the saturated count. kai_arena_free frees chunks and separately accounts for the arena live count.

Limits: Bulk reclamation is not a general cycle collector or a proof of escape safety.

## Source S43

[Kaikai 0.207.0: Core text](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/core/string.kai)

Inspected: slice, byte_slice, char_slice, indexing, iteration, split/join and radix parsing. Repeated char_slice walks from the start.

Limits: Contracts and wrappers inspected; no exhaustive Unicode or external builtin audit.

## Source S44

[Kaikai 0.207.0: List algorithms](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/core/list.kai)

Inspected: Stable merge with left-first ties, sort_by, index_of_loop and order-preserving partition.

Limits: No measured throughput or invalid-comparator guarantees.

## Source S45

[Kaikai 0.207.0: Library boundaries](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/stdlib-layout.md)

Inspected: Separates actor primitives from ahu restart policy; describes net.http, net.url and JSON derivation for sums.

Limits: Design map includes proposals; checked selected APIs against actual modules. No ahu qualification.

## Source S46

[Kaikai 0.207.0: Actor delivery](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/actors.md)

Inspected: Bounded policies, sender cancellation, no drop signal, links and monitors.

Limits: Not proof of progress or successful processing.

## Source S47

[Kaikai 0.207.0: Mailbox API](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/actor.kai)

Inspected: Overflow variants, code mapping and mailbox allocation.

Limits: Not a scheduler audit.

## Source S48

[Kaikai 0.207.0: HTTP client and helpers](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/net/http.kai)

Inspected: request, read_request, http_follow_loop, method rewrites, origin comparison, credentials and plaintext limits.

Limits: No live network use, TLS qualification or protocol conformance claim.

## Source S49

[Kaikai 0.207.0: URL resolution](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/net/url.kai)

Inspected: RFC 3986 references, encoded components and explicit exclusions from WHATWG behavior.

Limits: Not the parser used for HTTP redirects.

## Source S50

[Kaikai 0.207.0: Socket waits](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/net/tcp.kai)

Inspected: Blocking operations and distinct recv_bytes_timeout operation.

Limits: Lower-layer timeout availability does not bound HTTP.

## Source S51

[Kaikai 0.207.0: JSON binding](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/encoding/json_bind.kai)

Inspected: Unknown record keys versus unknown sum tags and the located tag error.

Limits: Runtime helpers, not an audit of generated code.

## Source S52

[Kaikai 0.207.0: Erased units](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/units-of-measure.md)

Inspected: Units as checked type labels erased before emission; no runtime introspection.

Limits: Implementation report, not measured zero cost.
