# Kaikai research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/kaikai.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-10-12 UTC. Scope: Official site and rolling repository read 2026-10-05; GitHub browser pages displayed release commit f7f69c01b01c00defdc4dac1410eda0531316603 (v0.130.0). The authoring study itself is dated April 26 and May 2, 2026; not a current-version rerun. 2026-10-12 check: repository VERSION now reads 0.141.0 (Hanga Roa edition, explicitly unstable before the Orongo edition) and the main branch page shows a single commit, so the earlier pin may no longer be browsable; re-read S1, S2, S4 and S5 and read the companion book source (chapters 1-9, 11-16 and appendix D, validated against 0.139.6) as S6-S23. Still partial: the repository reference docs (design.md, effects.md, structured-concurrency.md) and the kaikai-lang.org book pages could not be fetched (HTTP 429), so classifications rest on the book, which calls itself a reading book rather than a reference, plus README/homepage; S3 was not re-read. No execution.

[Source record](../records/kaikai.json)

## Design

Combines effects, isolated tasks and optimized counting with human/agent tooling. These are shared prior-art mechanisms, not automatically unique inventions [S1](#source-s1), [S5](#source-s5).

## Implementation

Repository describes self-hosting with C bootstrap and LLVM/native plus C paths. A shared frontend can give both backends the same wrong answer; parity is not an independent semantic proof [S1](#source-s1). The companion book documents the native in-process LLVM default, the cc-linked C backend and essentially static binaries; parity remains author-reported [S21](#source-s21).

## Strengths

The hole protocol limits candidate depth and exposes additional context on demand. Concurrency documents concrete cross-scope and effect-boundary restrictions and limitations [S2](#source-s2), [S3](#source-s3).

## Tradeoffs

Counting can add churn/retention, isolation can copy payloads, cooperative cancellation depends on yield points, and effect composition adds checker/diagnostic cost. None is a cost-free substitute for ownership or tracing [S1](#source-s1), [S3](#source-s3).

## Worked boundary

Proposed checks: hole candidate fits the type but not the task; private name leaks; cancellation meets a non-yielding worker; a handle crosses a sibling nursery through an opaque helper. Distinguish warnings from rejected programs and stop requests from joined completion [S2](#source-s2), [S3](#source-s3).

## Alternatives

Reuse Koka/Perceus, actor and structured-concurrency evidence before new trials. Compare plain-text diagnostics and established ANVL context with a local-first expandable view; retain mandatory build rejection of unfinished holes [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## ANVL implications

research/languages/kaikai.md routes F20/F21/F24/F25/F26 to B5/B6, F32/F34 to B3/B8/P01 and bootstrap parity to B9/B10. No new semantics or LOG005 blocker [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## Experiment

At an authorized consumer, compare equivalent correct-change tasks with independently graded tests, matched model/docs/budgets and recorded tool use; measure all tokens/time/repairs. For concurrency compare event/cleanup traces, copy/RC costs and latency tails, not just success counts [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## AI native considerations

The two historical comparisons did not support a JSON-tooling productivity advantage on their tested slices. Runtime diagnostic tools and source inspection confounded outcomes. Preserve that contrary evidence; an untested slice remains untested [S4](#source-s4).

## Open questions

Partial review: the 2026-10-12 pass classified every cell from the companion book (validated against 0.139.6) and README/homepage, but the repository reference docs and site pages were refused (HTTP 429), S3 was not re-read and VERSION is now 0.141.0 in an explicitly unstable edition. Book statements still need a reference check: the tour's 'no var' wording versus var cells with :=, Int overflow, Vec bounds, short-circuit and/or, cycles under Perceus, and default protocol methods. No compiler installed/run and no current-version agent trial. Units/regions/refinements and pipe efficiency remain review candidates, not selected ANVL additions [S1](#source-s1), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S6](#source-s6), [S7](#source-s7), [S9](#source-s9), [S23](#source-s23).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Immutable let with inferred or annotated types, var cells written with :=, inner-scope shadowing (same-scope rebinding is an error), if expressions and fn declarations whose block value is the result; there is no return keyword and short-circuit evaluation of and/or is not stated. | [S8](#source-s8), [S9](#source-s9), [S12](#source-s12) |
| [F02](../features/f02.md) | partial | No for or while statement: iteration is recursion with a documented tail-call guarantee, stdlib while/list.foreach functions and pipelines over lists/ranges; break/continue are not documented. | [S7](#source-s7), [S12](#source-s12) |
| [F03](../features/f03.md) | language | Nominal records with spread update, 2-4 element tuples, sum types with payload and payload-free constructors, unions of named types, match with literal/constructor/record/list/nested patterns and guards, and exhaustiveness enforced as a compile error. | [S8](#source-s8), [S10](#source-s10), [S11](#source-s11) |
| [F04](../features/f04.md) | language | Immutable linked lists with literal/spread syntax and lazy ranges; library copy-on-write Vec with buffer-sharing slices, mutable Array, HashMap and HashSet under the Mutable effect, and AVL-ordered Map. List indexing is O(n) via list.nth returning Option; Vec bounds behaviour is not described. | [S10](#source-s10), [S15](#source-s15) |
| [F05](../features/f05.md) | partial | String is Unicode text and Char is distinct; #{} interpolation; slice counts codepoints and clamps out-of-range indices, returning a String, while byte_slice counts bytes and returns an Option (corrected 2026-10-12). Format specifiers, graphemes, normalization and a general parse API are not described. | [S9](#source-s9), [S10](#source-s10) |
| [F06](../features/f06.md) | language | Signed 64-bit Int, IEEE double Real, fixed-width Int32/UInt32/UInt64/Int128 (Int32 wraps), opt-in BigInt/Decimal/DecimalBig/Rational, explicit conversions and truncating division; default Int overflow is unspecified. Units of measure are erased type labels. | [S5](#source-s5), [S7](#source-s7), [S9](#source-s9) |
| [F07](../features/f07.md) | language | First-class lambdas, closures that keep captured values when returned, function types, trailing lambdas, and handler resume as a one-shot continuation value (multi-shot separately). Mutable-capture rules and partial application are not described. | [S12](#source-s12), [S17](#source-s17) |
| [F08](../features/f08.md) | language | Pipelines desugar to eager list.map/flat_map/filter; lazy Stream with forcing sinks; effect-based generators; list.foldl/reduce. | [S12](#source-s12), [S17](#source-s17) |
| [F09](../features/f09.md) | partial | Multi-clause functions with case/when guards and tuples for several results; named, default and variadic parameters are not described. | [S10](#source-s10), [S12](#source-s12) |
| [F10](../features/f10.md) | partial | Records with priv fields and module-private declarations, immutable by default with copy-on-write Vec; kaikai has no classes. | [S10](#source-s10), [S14](#source-s14), [S16](#source-s16) |
| [F11](../features/f11.md) | partial | Operators map to protocols (== Eq, < Ord, + Add, ++ Concat); method-call syntax supplies the receiver implicitly as the first argument (UFCS, ch06). Overloading rules are not described. | [S12](#source-s12), [S15](#source-s15) |
| [F12](../features/f12.md) | language | Protocols with impl ... for, single dispatch on Self resolved statically, [T: P + Q] bounds, one impl per (protocol, type) pair with an orphan rule, and derive for Show/Eq/Ord/Hash/Serialize; default methods and laws are not described. | [S15](#source-s15) |
| [F13](../features/f13.md) | partial | Protocol dispatch is static and monomorphized; union type-test arms narrow to a member type at run time. Dynamic dispatch and dynamic loading are not described. | [S11](#source-s11), [S15](#source-s15) |
| [F14](../features/f14.md) | absent | kaikai has no classes, so implementation inheritance (and contract inheritance) does not exist; reuse is through protocols, records and functions. | [S16](#source-s16), [S15](#source-s15) |
| [F15](../features/f15.md) | language | Bracketed type parameters on functions and types (Option[a], Result[a, e]), protocol bounds and monomorphized generic calls; let types are inferred while parameter types are mandatory. Bounds do not propagate to callees. | [S8](#source-s8), [S9](#source-s9), [S12](#source-s12), [S15](#source-s15) |
| [F16](../features/f16.md) | language | Nominal records (identical fields stay distinct), unions of named types with implicit upcast, Option instead of null, and type-test narrowing patterns (flow-sensitive narrowing is not described). | [S8](#source-s8), [S10](#source-s10), [S11](#source-s11) |
| [F17](../features/f17.md) | partial | Refinement types (Int where self >= 0) checked statically for literals and at run time elsewhere; units/currencies as erased type labels; higher-kinded protocol parameters do not parse. Dependent types are not described. | [S5](#source-s5), [S15](#source-s15), [S16](#source-s16) |
| [F18](../features/f18.md) | language | One file per module, import with selective and aliased forms, pub exports with private default, priv record fields, and contested bare names rejected until qualified. | [S10](#source-s10), [S14](#source-s14) |
| [F19](../features/f19.md) | partial | No borrow checker or lifetime annotations: records/lists/strings are immutable, Vec is copy-on-write, Array/Ref mutation is visible through aliases under Mutable, fibers share no pointers, and opt-in region blocks free an arena wholesale. | [S5](#source-s5), [S10](#source-s10), [S18](#source-s18) |
| [F20](../features/f20.md) | language | Handler finally clauses run on normal return, abandoned resume and cooperative cancellation; nurseries join children; panic aborts the process without unwinding, and opaque C resources are never freed automatically. | [S17](#source-s17), [S18](#source-s18), [S21](#source-s21) |
| [F21](../features/f21.md) | language | Perceus inserts reference-count decrements at last use, frees at zero and reuses memory in place; counting is per fiber without synchronization and there is no garbage collector. Cycles and weak references are not described. | [S1](#source-s1), [S5](#source-s5), [S18](#source-s18) |
| [F22](../features/f22.md) | language | extern "C" functions carry the Ffi effect, extern "C" types cross as C structs and opaque handles are boxed; C callbacks, unions, bitfields and variadics are rejected and the book describes no separate unsafe keyword. | [S21](#source-s21), [S22](#source-s22) |
| [F23](../features/f23.md) | language | Option and Result sums with postfix ! propagating None/Err through the return type; 'invisible exceptions' do not exist (non-local control uses effects); panic, failed contracts and reached holes abort the process. | [S8](#source-s8), [S16](#source-s16), [S17](#source-s17), [S20](#source-s20) |
| [F24](../features/f24.md) | language | Effect rows declared and enforced in signatures, handlers with one-shot resume, second-class named capabilities that cannot escape their handle, and requires/ensures plus refinement types checked by an interval evaluator with runtime asserts kept in release builds. | [S1](#source-s1), [S16](#source-s16), [S17](#source-s17) |
| [F25](../features/f25.md) | language | Fibers through the Spawn effect, nurseries that join every child, cooperative cancellation at explicit yield points, select and actor receive_timeout; no async/await or Future, and no built-in timeout for arbitrary work. Opaque brand flows may only warn [S3]. | [S3](#source-s3), [S18](#source-s18), [S19](#source-s19) |
| [F26](../features/f26.md) | language | M:N work-stealing scheduler over per-fiber heaps with copied (or Perceus-moved) messages, stdlib actors with typed mailboxes; races are author-stated to be prevented by construction because fibers share no memory. Channels are not described. | [S18](#source-s18), [S19](#source-s19) |
| [F27](../features/f27.md) | partial | Links, monitors and trap-exit support user-written supervision; no supervisor trees, restart policies, distribution or durable state are described. | [S19](#source-s19) |
| [F28](../features/f28.md) | partial | #[derive(...)] for the five stdlib protocols on records and #[derive(Json)] for records; editions with kai migrate AST rewriting. Macros and compile-time evaluation are not described. | [S7](#source-s7), [S15](#source-s15), [S21](#source-s21) |
| [F29](../features/f29.md) | partial | Typed holes (? and ?name) report expected type, local scope and bounded candidates, emit --holes-json, compile with a warning and panic when reached unless --strict-holes; reflection is not described. Partial (2026-10-12 independent check): typed holes are the only F29 mechanism the book describes. | [S2](#source-s2), [S20](#source-s20) |
| [F30](../features/f30.md) | library | Stdlib effects for stdio, Env, File, Log/Trace, wall and monotonic Clock, Random versus SecureRandom, TCP/Unix/UDP sockets, DNS, Process and Signal, plus encoding.json; no HTTP effect is in the catalog. | [S14](#source-s14), [S22](#source-s22) |
| [F31](../features/f31.md) | tooling | kai.toml manifest with git or path dependencies, kai.lock pinning exact commit SHAs, SHA-keyed shared cache, minimum-version selection and no central registry; edition pinning per package. The repository README says git-based dependencies are deferred, which contradicts the book; unresolved as of 2026-10-12. | [S1](#source-s1), [S14](#source-s14), [S21](#source-s21) |
| [F32](../features/f32.md) | tooling | kai test/check/bench/mutate, canonical kai fmt with configurable width, opt-in kai lint, kai lsp (hover, goto, completion, signature help, diagnostics), --diags-json/--effects-json/--holes-json and DWARF debug builds; no overall quality qualification. | [S1](#source-s1), [S2](#source-s2), [S13](#source-s13), [S21](#source-s21) |
| [F33](../features/f33.md) | tooling | Native in-process LLVM backend by default and a portable C backend through cc; binaries are essentially static apart from libc. Cross-compilation and WebAssembly are not described; backend parity remains author-reported. | [S1](#source-s1), [S21](#source-s21) |
| [F34](../features/f34.md) | partial | Local-first context and bounded candidates, agent workflow guidance without measured evaluation, plus small historical authoring comparisons with null/negative direction. No demonstrated general AI advantage. | [S2](#source-s2), [S4](#source-s4), [S20](#source-s20) |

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
