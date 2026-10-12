# Gleam research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/gleam.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Gleam v1.19.0 (2026-10-05) with rolling tour/CLI docs; gleam_stdlib 1.0.5 and gleam_otp 1.3.0 documents, not a pinned compiler trial. 2026-10-12 check: version updated, review implementation note corrected for the abstract-forms backend, no support changes.

[Source record](../records/gleam.json)

## Design

Small typed functional core: nominal variants, exhaustive cases, opaque construction and explicit results favor regularity over many interchangeable abstractions. [S1](#source-s1), [S2](#source-s2), [S4](#source-s4), [S6](#source-s6), [S14](#source-s14)

## Implementation

Compiler targets Erlang/JavaScript representations; since v1.19.0 the BEAM target emits Erlang abstract forms rather than Erlang source (Erlang source remains a teaching/testing target). Externals are trusted signatures; decoding is the checked alternative for genuinely unknown input. Actor behavior is a library/backend capability. [S9](#source-s9), [S10](#source-s10), [S11](#source-s11), [S14](#source-s14), [S16](#source-s16)

## Strengths

A narrow core plus package-interface JSON and generated decoders gives ANVL a concrete semantic-tooling baseline rather than an AI-native slogan. [S9](#source-s9), [S12](#source-s12), [S14](#source-s14)

## Tradeoffs

Continuation-style use can obscure control flow when overused. Foreign calls and target-specific binary representations complicate portable guarantees despite shared source. [S5](#source-s5), [S8](#source-s8), [S11](#source-s11)

## Worked boundary

A JavaScript array and an Erlang list can reach different decoder paths. Core integer division by zero returns zero whereas int.divide returns Error; API similarity does not imply identical failure policy. A checked source package does not typecheck an in-flight Erlang upgrade, and a library's manifest does not freeze downstream consumers. [S9](#source-s9), [S13](#source-s13), [S14](#source-s14), [S15](#source-s15) Ordering is never implicit: < is Int-only, <. is Float-only, and sorting takes an explicit comparator, while == is structural for every type. [S17](#source-s17)

## Alternatives

Compare explicit callback/Result composition with richer traits/effects and handwritten validators. Preserve a simple-language baseline rather than assume more features improve repair.

## ANVL implications

B2/B3/B6/B8: compare regular variant/decoder interfaces, labelled calls and compiler-produced semantic JSON under existing F03/F09/F23/F34. Do not import zero-division policy without approval.

## Experiment

Unrun proposal: freeze malformed records, unknown variant tags, duplicate labels and binary boundary fixtures; independently specify accepted values and exact error paths. Cross-target acceptance drift or unsafe decoder generation falsifies portability/tooling hypotheses.

## AI native considerations

Hypothesis: uniform APIs and compiler-generated structure reduce schema guessing; evaluate repair accuracy and token cost, including a foreign-signature trap, before claiming agent superiority. [S9](#source-s9), [S11](#source-s11), [S12](#source-s12)

## Open questions

Advanced associated/GADT-style relations remain unestablished rather than inferred from ordinary polymorphism. Backend GC/lifetime and foreign-schema hypotheses need the recorded experiments; no full ecosystem security or runtime qualification claimed.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Functions, bindings and case-based control appear throughout the typed examples. | [S2](#source-s2), [S9](#source-s9) |
| [F02](../features/f02.md) | partial | Recursion and collection functions provide iteration; no loop statements. | [S3](#source-s3) |
| [F03](../features/f03.md) | language | Custom variants plus exhaustive case analysis. | [S1](#source-s1), [S2](#source-s2) |
| [F04](../features/f04.md) | library | Typed list, dictionary and set library surface; decoder examples cover nested collection values. | [S9](#source-s9) |
| [F05](../features/f05.md) | partial | Strings and bit-array segments; backend restrictions mean not identical binary operations everywhere. | [S8](#source-s8), [S9](#source-s9) |
| [F06](../features/f06.md) | partial | Int library exposes checked operations and target-specific bitwise costs; not every numeric domain. | [S13](#source-s13) |
| [F07](../features/f07.md) | language | Functions passed to combinators; use expresses a callback continuation. | [S5](#source-s5), [S9](#source-s9) |
| [F08](../features/f08.md) | partial | Higher-order collection traversal is available; generator/lazy-sequence coverage unestablished. | [S3](#source-s3), [S9](#source-s9) |
| [F09](../features/f09.md) | partial | Calls support labels; optional arguments are explicitly excluded from the intended core. | [S7](#source-s7), [S14](#source-s14) |
| [F10](../features/f10.md) | language | Opaque constructors hide representations behind module functions. | [S6](#source-s6) |
| [F11](../features/f11.md) | partial | Record fields and ordinary module functions; broad extension/property mechanisms not established. | [S1](#source-s1), [S6](#source-s6) |
| [F12](../features/f12.md) | partial | Explicit callbacks and variants cover abstraction; the FAQ excludes type classes/traits from core design. | [S14](#source-s14), [S9](#source-s9) |
| [F13](../features/f13.md) | partial | Generic decoder/callback composition and explicit variants cover some abstraction needs; no trait/plugin guarantee. | [S1](#source-s1), [S9](#source-s9) |
| [F14](../features/f14.md) | absent | Object orientation, hence native class implementation inheritance, is excluded; opaque records and functions supply composition. | [S14](#source-s14) |
| [F15](../features/f15.md) | partial | Generic Decoder(t) and polymorphic combinators; specialization strategy not inspected. | [S9](#source-s9) |
| [F16](../features/f16.md) | partial | Explicit options/results and discriminated variants; not arbitrary structural union subtyping. | [S1](#source-s1), [S9](#source-s9) |
| [F17](../features/f17.md) | unknown | Selected sources do not establish this complete capability bundle; retain as an explicit review question, not absence. | unverified |
| [F18](../features/f18.md) | language | File modules, imports, aliases and opaque exports. | [S4](#source-s4), [S6](#source-s6) |
| [F19](../features/f19.md) | partial | Immutable structurally shared data limits mutation; the FAQ excludes affine/linear types, so this is not borrow checking. | [S14](#source-s14) |
| [F20](../features/f20.md) | partial | Use provides callback-scoped patterns, but cleanup behavior belongs to the supplied function. | [S5](#source-s5) |
| [F21](../features/f21.md) | language | Automatic GC is inherited from Erlang/JavaScript VMs; no manual-memory profile is claimed. | [S14](#source-s14) |
| [F22](../features/f22.md) | partial | Erlang/JavaScript externals provide host interop, not a reviewed C ABI or freestanding profile. | [S11](#source-s11) |
| [F23](../features/f23.md) | language | Result and Option carry expected failure/absence; invalid foreign declarations remain a trust boundary. | [S9](#source-s9), [S11](#source-s11) |
| [F24](../features/f24.md) | partial | Gleam is impure; compiler-internal limited effect tracking is not a published whole-program authority system. | [S14](#source-s14), [S9](#source-s9) |
| [F25](../features/f25.md) | partial | Callback composition and actor operations; whole cancellation/structured-task contract not established. | [S5](#source-s5), [S10](#source-s10) |
| [F26](../features/f26.md) | partial | OTP actor library supplies typed messaging and restart-compatible named subjects; distributed upgrade policy remains separate. | [S10](#source-s10) |
| [F27](../features/f27.md) | partial | Erlang hot loading is usable, but upgrades cannot be typechecked against already-running code; OTP callback/state compatibility remains manual. | [S14](#source-s14), [S10](#source-s10) |
| [F28](../features/f28.md) | tooling | Language-server decoder generation is code generation, not proof of a general macro language. | [S9](#source-s9) |
| [F29](../features/f29.md) | partial | Dynamic decoding introspects host values; no unrestricted reflection claim. | [S9](#source-s9) |
| [F30](../features/f30.md) | partial | Core avoids host-specific argv/environment facilities; separately versioned packages provide those operations for selected hosts. | [S15](#source-s15) |
| [F31](../features/f31.md) | tooling | Integrated Hex tooling locks application dependencies in manifest.toml; that manifest is not published to constrain consumers of the library. | [S15](#source-s15), [S12](#source-s12) |
| [F32](../features/f32.md) | tooling | Integrated Hex, build/test/format and package metadata export; solver/security details still require targeted checks. | [S12](#source-s12) |
| [F33](../features/f33.md) | partial | Erlang and JavaScript targets share source but differ at foreign and binary boundaries. | [S8](#source-s8), [S11](#source-s11) |
| [F34](../features/f34.md) | partial | JSON interface export and canonical formatting support tools; fix is currently no-op and agent gains unmeasured. | [S12](#source-s12) |

## Source S1

[Custom types](https://tour.gleam.run/data-types/custom-types/)

Inspected: Whole short page: nominal custom variants and case matching.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Case expressions](https://tour.gleam.run/flow-control/case-expressions/)

Inspected: Whole short page: pattern matching and exhaustiveness.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Recursion](https://tour.gleam.run/flow-control/recursion/)

Inspected: Whole short page: recursion replaces loop syntax.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Modules](https://tour.gleam.run/basics/modules/)

Inspected: Whole short page: file modules, import aliases.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Use expressions](https://tour.gleam.run/advanced-features/use/)

Inspected: Continuation desugaring and overuse warning.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Opaque types](https://tour.gleam.run/advanced-features/opaque-types/)

Inspected: Hidden constructors and module-defined construction.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Labelled arguments](https://tour.gleam.run/functions/labelled-arguments/)

Inspected: Public labels versus parameter names.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[Bit arrays](https://tour.gleam.run/data-types/bit-arrays/)

Inspected: Segment size, endianness and target limitations.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S9

[Dynamic decoders](https://gleam-stdlib.hexdocs.pm/gleam/dynamic/decode.html)

Inspected: Generic Decoder, runtime boundary, generated decoder action, target differences.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S10

[OTP actors](https://gleam-otp.hexdocs.pm/gleam/otp/actor.html)

Inspected: Builder, selectors, named subjects, unexpected message handling.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S11

[Externals](https://gleam.run/documentation/externals/)

Inspected: Foreign declarations, representation contracts, target fallbacks and external types.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S12

[Command-line reference](https://gleam.run/documentation/command-line-reference/)

Inspected: Build, test, format, Hex commands, package-interface JSON, fix currently no-op.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S13

[Integer library](https://gleam-stdlib.hexdocs.pm/gleam/int.html)

Inspected: Core zero division versus checked division; bitwise target behavior.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S14

[FAQ and exclusions](https://gleam.run/frequently-asked-questions/)

Inspected: Core omissions, immutable/impure model, library messaging, GC and unchecked hot-upgrade types.

Limits: Design rationale is not independent performance evidence.

## Source S15

[Writing Gleam](https://gleam.run/writing-gleam/)

Inspected: Manifest locking, dependency-vs-library publication distinction, host helpers, tests and escript deployment.

Limits: Selected documentary review, no runtime execution.

## Source S16

[Gleam v1.19.0 release post](https://gleam.run/news/gleam-doesnt-compile-to-erlang-source-anymore/)

Inspected: BEAM target now emits Erlang abstract forms rather than Erlang source; no language changes described.

Limits: Release announcement; no compiler execution in this pass.

## Source S17

[Gleam for Elm users](https://gleam.run/cheatsheets/gleam-for-elm-users/)

Inspected: Optional annotations, Int-only < and Float <., no exceptions, functions may perform effects directly.

Limits: Comparison cheatsheet; selected rows only.
