# Ruby research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/ruby.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Ruby 3.4 documentation, intentionally versioned; no claim this is newest or all alternate VM behavior. 2026-10-12 check: Ruby 4.0.0 (released 2025-12-25) is the current release line [S14]; 4.0 docs were used for pattern matching, Data, Exception and Array, and 4.0 NEWS records Ractor::Port (Ractor still experimental), core Set and RBS 3.10.0 [S13]; no execution.

[Source record](../records/ruby.json)

## Design

Ruby makes blocks and dynamically dispatched methods central to library-defined APIs. Refinements deliberately localize extensions to avoid global lookup changes while retaining flexible composition. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3)

## Implementation

Ruby 3.4 documents GC controls, YJIT and experimental Ractor behavior. Those profiles require separate pins; source-linked examples are not our execution or cross-VM qualification. [S4](#source-s4), [S5](#source-s5), [S6](#source-s6)

## Strengths

Compact domain APIs and reusable block patterns; lexical extension boundaries offer a middle ground between global monkey-patching and only free functions. [S2](#source-s2), [S3](#source-s3)

## Tradeoffs

Callables that look similar differ in arity and return destination. Lookup depends on definition scope. JIT/GC tuning and experimental concurrency add operational/version costs. [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S6](#source-s6)

## Worked boundary

A non-lambda callable escaping its enclosing method can lack a valid return target. A wrapper defined outside a refinement does not acquire the caller's lexical method selection. A C extension marked Ractor-safe still needs an implementation argument; an older lockfile lacking checksums is not upgraded merely by installing. [S2](#source-s2), [S3](#source-s3), [S9](#source-s9), [S10](#source-s10)

## Alternatives

Compare explicit callbacks with compact block sugar; ordinary delegation/free functions with lexical extension methods; structured task libraries with isolated-message workers.

## ANVL implications

B3/B4/B6 retain invocation/escape and lookup identity in any convenient syntax; B5 gates isolation; B8/B9 require explanation of selected method/provider. No implicit Ruby-style dynamic authority.

## Experiment

Unrun: wrong arity, zero/two callback calls, escaped return and a predeclared wrapper with colliding methods. Independent literal traces and selected-provider IDs must agree; only survivors get readability/repair/retention measurements.

## AI native considerations

Hypothesis: concise DSLs help agent output but hidden lookup/control can hinder review. Compare complete tasks, not token counts; model-produced metaprogramming does not satisfy independent validation. [S2](#source-s2), [S3](#source-s3), [S8](#source-s8), [S12](#source-s12)

## Open questions

Advanced associated/GADT-style tooling and a durable-supervision framework are not established. Ruby 3.4 runtime versus master 4.1 native guidance/RBS 4.0 support must be pinned in future experiments; no execution or quantitative AI benefit claimed. Ruby 4.0.0 is now current; its Ractor API differs from the 3.4 pages (Ractor::Port) and it bundles RBS 3.10.0 [S13](#source-s13), [S14](#source-s14).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Dynamic bindings, expressions and method definitions supply ordinary sequential computation. | [S1](#source-s1), [S7](#source-s7) |
| [F02](../features/f02.md) | language | Loop/iterator-block control includes nonlocal exits whose destination depends on the callable form. | [S1](#source-s1), [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Structural pattern matching (array/hash/find patterns, guards, \| alternatives, deconstruct hooks) with a run-time NoMatchingPatternError; Data.define value objects with #with copies. No static exhaustiveness. | [S1](#source-s1), [S15](#source-s15), [S16](#source-s16) |
| [F04](../features/f04.md) | partial | Array and Hash provide sequence/keyed storage, and Set is a core class since 4.0; library operations choose mutation versus returned collections. | [S1](#source-s1), [S11](#source-s11), [S13](#source-s13) |
| [F05](../features/f05.md) | partial | String literals and standard text/encoding facilities coexist with binary processing; exact encoding and regex contracts need pinned APIs. | [S1](#source-s1), [S11](#source-s11) |
| [F06](../features/f06.md) | partial | Numeric literals/classes support ordinary arithmetic; precision/decimal/vector behavior is a selected-library question. | [S1](#source-s1), [S11](#source-s11) |
| [F07](../features/f07.md) | language | Blocks, Proc and lambda with distinct arity/control behavior. | [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Iteration/block protocols available; complete lazy-generator behavior needs library pin. | [S1](#source-s1), [S2](#source-s2) |
| [F09](../features/f09.md) | language | Positional/default/keyword/rest arguments. | [S7](#source-s7) |
| [F10](../features/f10.md) | language | Classes and modules group behavior/state; block closures provide another encapsulation mechanism. | [S1](#source-s1), [S2](#source-s2) |
| [F11](../features/f11.md) | language | Dynamic methods and lexical refinements support fluent APIs; refinements follow definition scope, not the caller's wishes. | [S3](#source-s3), [S7](#source-s7) |
| [F12](../features/f12.md) | tooling | RBS describes class/module method contracts and mixins; optional signatures are not dynamic dispatch enforcement. | [S8](#source-s8) |
| [F13](../features/f13.md) | language | Receiver lookup selects methods at runtime; a predeclared wrapper retains its lexical refinement context. | [S3](#source-s3), [S7](#source-s7) |
| [F14](../features/f14.md) | partial | Class inheritance and module composition coexist; lexical refinements offer local adaptation instead of global mutation. | [S1](#source-s1), [S3](#source-s3) |
| [F15](../features/f15.md) | tooling | RBS parameterized collection signatures and callable overloads express reuse; the runtime remains dynamically typed. | [S8](#source-s8) |
| [F16](../features/f16.md) | tooling | RBS unions and optional types document/analyze alternate values; Ruby runtime checks are separate. | [S8](#source-s8) |
| [F17](../features/f17.md) | unknown | Optional static type tools are not established by inspected runtime docs; no claim they are absent from ecosystem. | unverified |
| [F18](../features/f18.md) | partial | Modules organize methods/constants; dependency packages are separate. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Ractor transfer/sharing restrictions are scoped, not general compile-time borrowing. | [S4](#source-s4) |
| [F20](../features/f20.md) | partial | ensure runs exit cleanup, but exact resource release still depends on the library's block/close contract. | [S1](#source-s1), [S2](#source-s2) |
| [F21](../features/f21.md) | language | Garbage collection with implementation-specific controls and metrics. | [S5](#source-s5) |
| [F22](../features/f22.md) | partial | C extensions expose native layouts and pointers; VALUE liveness needs RB_GC_GUARD and extension authors must justify Ractor safety. | [S10](#source-s10) |
| [F23](../features/f23.md) | language | Exceptions with Exception#cause chaining and callable return/break rules propagate different completions; non-lambda return can lack a live target. | [S1](#source-s1), [S2](#source-s2), [S17](#source-s17) |
| [F24](../features/f24.md) | partial | Ractor shareability/isolation restrictions constrain shared values; they do not constitute a whole-program effect or permission system. | [S4](#source-s4), [S10](#source-s10) |
| [F25](../features/f25.md) | partial | Ractor offers concurrency, but does not establish lexical child-task ownership or general structured cancellation. | [S4](#source-s4) |
| [F26](../features/f26.md) | partial | Experimental Ractor isolates concurrent state and restricts sharing; Ruby 4.0 replaced Ractor.yield/take with Ractor::Port. Foreign extensions must uphold that isolation. | [S4](#source-s4), [S10](#source-s10), [S13](#source-s13) |
| [F27](../features/f27.md) | unknown | Selected sources do not establish this complete capability bundle; retain as an explicit review question, not absence. | unverified |
| [F28](../features/f28.md) | partial | Dynamic method definition can build DSLs; compile-time staging safety is not inferred from metaprogramming convenience. | [S1](#source-s1), [S7](#source-s7) |
| [F29](../features/f29.md) | partial | Runtime class/method introspection supports adaptation; reflective lookup must preserve refinement/version context. | [S1](#source-s1), [S3](#source-s3), [S7](#source-s7) |
| [F30](../features/f30.md) | library | Standard/default/bundled libraries provide socket, path and runtime services; versions and external database/crypto integrations require separate pins. | [S11](#source-s11) |
| [F31](../features/f31.md) | tooling | RubyGems/Bundler locks and explicit sources support reproducibility; installation runs code, and older lockfiles need explicit checksum upgrade. | [S9](#source-s9) |
| [F32](../features/f32.md) | tooling | rdbg provides interactive source debugging; RBS adds machine-readable API signatures and Ripper is in the standard-library catalogue. | [S12](#source-s12), [S8](#source-s8), [S11](#source-s11) |
| [F33](../features/f33.md) | partial | Documented VM/YJIT profile; portable/native/embedding parity is unqualified. | [S6](#source-s6) |
| [F34](../features/f34.md) | partial | RBS contracts, lexical refinements and lock provenance can aid safe edits; native extensions and install scripts remain trusted execution, not AI-safe by default. | [S8](#source-s8), [S9](#source-s9), [S3](#source-s3) |

## Source S1

[Ruby syntax](https://docs.ruby-lang.org/en/3.4/syntax_rdoc.html)

Inspected: Control, pattern, literals, methods, classes/modules and exception surface.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Proc](https://docs.ruby-lang.org/en/3.4/Proc.html)

Inspected: Lambda/proc arity, nonlocal control and source-linked implementation snippets.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Refinements](https://docs.ruby-lang.org/en/3.4/syntax/refinements_rdoc.html)

Inspected: Lexical activation and wrapper lookup boundaries.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Ractor](https://docs.ruby-lang.org/en/3.4/Ractor.html)

Inspected: Experimental isolation/concurrency APIs and warning in implementation.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[GC](https://docs.ruby-lang.org/en/3.4/GC.html)

Inspected: Major/minor/incremental collection controls and implementation-specific metrics.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[YJIT](https://docs.ruby-lang.org/en/3.4/yjit/yjit_md.html)

Inspected: JIT deployment/tuning documentation; no author performance number reproduced.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Methods](https://docs.ruby-lang.org/en/3.4/syntax/methods_rdoc.html)

Inspected: Method definitions, positional/default/keyword/rest arguments and returns.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[RBS signature language](https://github.com/ruby/rbs)

Inspected: README signature example: method overloads, blocks, parameterized collections, union and optional types.

Limits: Current README targets Ruby 4.0; not runtime enforcement or executed checker validation.

## Source S9

[RubyGems security](https://guides.rubygems.org/security/)

Inspected: Install authority, scoped credentials, explicit gem sources, lockfile/checksum and cooldown limitations.

Limits: Selected documentary review, no runtime execution.

## Source S10

[C extension guide](https://docs.ruby-lang.org/en/master/extension_rdoc.html)

Inspected: VALUE conversion, RB_GC_GUARD liveness and C-extension Ractor safety.

Limits: Master Ruby 4.1 development guide; do not assume version parity with Ruby 3.4 profile.

## Source S11

[Standard libraries](https://docs.ruby-lang.org/en/master/standard_library_md.html)

Inspected: Default/bundled gem distinction and host/library catalogue.

Limits: Master catalogue; independently updatable gems require separate pins.

## Source S12

[Ruby debugger](https://github.com/ruby/debug)

Inspected: README rdbg launch, breakpoint and interactive debugging.

Limits: Selected documentary review, no runtime execution.

## Source S13

[NEWS for Ruby 4.0.0](https://docs.ruby-lang.org/en/4.0/NEWS_md.html)

Inspected: Fetched 2026-10-12: Ractor::Port replaces Ractor.yield/Ractor#take, Ractor#join/value, shareable_proc; Ractors "closer to leaving experimental status"; experimental Ruby::Box; Set is a core class; experimental ZJIT; Array#rfind/find; SortedSet no longer autoloaded; RBS 3.10.0 bundled.

Limits: Change summary, not full API semantics. Ruby 4.0 documentation; selected documentary review, no execution.

## Source S14

[Ruby 4.0.0 Released (announcement)](https://www.ruby-lang.org/en/news/2025/12/25/ruby-4-0-0-released/)

Inspected: Search-result title and dated URL (2025-12-25) for the 4.0.0 release announcement.

Limits: Page body could not be fetched on 2026-10-12 (proxy rate limit); used only for the release date.

## Source S15

[Pattern matching (Ruby 4.0)](https://docs.ruby-lang.org/en/4.0/syntax/pattern_matching_rdoc.html)

Inspected: case/in, array/hash/find patterns, | alternatives without bindings, if/unless guards, deconstruct/deconstruct_keys, NoMatchingPatternError, pin operator, => and in one-line forms.

Limits: Ruby 4.0 documentation; selected documentary review, no execution.

## Source S16

[Data (Ruby 4.0)](https://docs.ruby-lang.org/en/4.0/Data.html)

Inspected: Data.define value objects: positional/keyword construction with required members, #with copies, == by class and values, eql?/hash, deconstruct hooks, no writers and frozen instances.

Limits: Introduction version not stated on the page. Ruby 4.0 documentation; selected documentary review, no execution.

## Source S17

[Exception (Ruby 4.0)](https://docs.ruby-lang.org/en/4.0/Exception.html)

Inspected: Exception#cause returns the previous $! (nested rescue example), detailed_message/full_message, hierarchy with StandardError.

Limits: Ruby 4.0 documentation; selected documentary review, no execution.

## Source S18

[Array (Ruby 4.0)](https://docs.ruby-lang.org/en/4.0/Array.html)

Inspected: Method summaries: sort/sort!, sort_by!, bsearch/bsearch_index (nil when no element found), uniq/uniq! example keeping first occurrences, fetch IndexError, find_index.

Limits: Fetcher only reached the method summaries and the detailed docs through cycle; sort stability and bsearch modes were not read. Ruby 4.0 documentation; selected documentary review, no execution.
