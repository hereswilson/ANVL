# PHP research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/php.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: Rolling multi-version official PHP manual; features annotated from PHP 8.x where stated, not one pinned interpreter/framework release.

[Source record](../records/php.json)

## Design

PHP combines dynamic application programming with increasingly explicit declarations and composition facilities. Runtime type checks and traits help incremental API discipline without converting the language into a whole-program static verifier. [S1](#source-s1), [S2](#source-s2)

## Implementation

Fibers preserve an independent stack and can suspend through deep calls; their scheduler is not supplied by that fact alone. Garbage collection and runtime extensions contribute capabilities separate from syntax. [S4](#source-s4), [S5](#source-s5), [S11](#source-s11)

## Strengths

Practical application surface, reusable traits and runtime declaration checks. Explicit conflict handling avoids silently picking one same-named method. [S1](#source-s1), [S2](#source-s2)

## Tradeoffs

Caller strictness and reference mutation complicate boundary assumptions. Fiber suspension is less visible in signatures; ecosystem/tooling contracts vary by deployed extensions and version. [S1](#source-s1), [S4](#source-s4), [S11](#source-s11)

## Worked boundary

A typed by-reference parameter is checked at entry but can be assigned a different kind before return [S1](#source-s1). Finally can replace a body failure while retaining it as previous; trait aliases do not remove the original method. Integer overflow changes numeric kind. Array keys 1 and '1' collide; changing an inherited parameter name can preserve signature compatibility yet break named calls. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S13](#source-s13), [S18](#source-s18), [S19](#source-s19)

## Alternatives

Compare checked adapters and explicit delegation with coercing declarations/traits; explicit Result/completion records with exception chaining; visible suspension with library fibers.

## ANVL implications

B2/B4/B7 require one explicit validation/coercion policy; B3/B5/B6 expose callback/suspension/cleanup histories. Use ordinary libraries and existing feature owners before adding syntax.

## Experiment

Unrun: same request through two caller profiles, reference output-type change, colliding traits and simultaneous body/finally errors. An independent accepted-value and event/exception oracle rejects divergent semantics before API-density or runtime measurement. Add independently expected key-collision, integer-overflow and named-override cases to B2/B3 before comparing concision.

## AI native considerations

Hypothesis: coherent typed library conventions improve agent repair, but declaration presence does not prove data validation or permissions. Evaluate malicious inputs and changed callers under pinned configuration. [S1](#source-s1), [S8](#source-s8), [S10](#source-s10)

## Open questions

Durable supervision and advanced type-level mechanisms remain unverified. PHPUnit's detailed manual was inaccessible; project distribution and analyzer workflow were inspected. Native FFI lifetime, Unicode extensions, numeric platform width and framework behavior need pins before executable comparison; no implementation or performance qualification.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Dynamic bindings, arithmetic and function declarations support ordinary computation. | [S6](#source-s6) |
| [F02](../features/f02.md) | language | Conditional and loop statements support application control flow; fiber suspension is a separate mechanism. | [S4](#source-s4), [S6](#source-s6) |
| [F03](../features/f03.md) | partial | Arrays, objects, enums and matching; not a uniform exhaustive ADT system. | [S6](#source-s6) |
| [F04](../features/f04.md) | partial | Arrays are ordered maps serving list/dictionary roles; numeric-string, float and boolean keys can coerce to the same integer key and overwrite. | [S18](#source-s18) |
| [F05](../features/f05.md) | partial | Strings are byte sequences; indexing is not Unicode-character indexing. Unicode processing requires chosen mbstring/intl or appropriate regex modes. | [S14](#source-s14) |
| [F06](../features/f06.md) | partial | Signed integers have platform-dependent width and overflow to float; intdiv supplies integer division. Arbitrary precision/decimal require separate extensions. | [S13](#source-s13) |
| [F07](../features/f07.md) | language | Closure values support higher-order callables; use captures explicitly by value or reference, with different later-mutation behavior. | [S20](#source-s20) |
| [F08](../features/f08.md) | language | Generator functions yield into foreach through forward-only Iterator objects without constructing the complete result array. | [S17](#source-s17) |
| [F09](../features/f09.md) | language | Named, default, variadic and unpacked calls exist. Defaults apply to omission, not explicit null; arguments are evaluated left to right. | [S16](#source-s16) |
| [F10](../features/f10.md) | language | Classes group properties and methods; readonly classes restrict property mutation/declaration but do not establish ownership of referenced objects. | [S19](#source-s19), [S1](#source-s1) |
| [F11](../features/f11.md) | language | Instance methods use the receiver through this; non-static methods cannot be called statically in PHP 8. Property/extension policies are version-specific. | [S19](#source-s19) |
| [F12](../features/f12.md) | language | Interfaces specify callable contracts and traits reuse methods with explicit conflict resolution; generic bounds are analyzer tooling, not native generics. | [S1](#source-s1), [S2](#source-s2), [S10](#source-s10) |
| [F13](../features/f13.md) | language | Receiver-based overridden methods enable heterogeneous object APIs; signature compatibility is checked, but renamed parameters can still break named callers. | [S19](#source-s19) |
| [F14](../features/f14.md) | language | Single class inheritance permits overrides unless final; traits supply additional composition with explicit collision rules. | [S19](#source-s19), [S2](#source-s2) |
| [F15](../features/f15.md) | tooling | PHPStan PHPDoc templates express bounds, inference and generic call relationships; analyzer assumptions do not add native runtime generics. | [S10](#source-s10) |
| [F16](../features/f16.md) | partial | Nullable/union/intersection declarations; not general structural/dependent typing. | [S1](#source-s1) |
| [F17](../features/f17.md) | unknown | The reviewed native declarations/PHPDoc templates do not establish associated types, GADTs or general type computation; those advanced mechanisms remain unverified. | unverified |
| [F18](../features/f18.md) | partial | Namespaces and visibility exist; dependency resolution is tooling. | [S6](#source-s6) |
| [F19](../features/f19.md) | partial | References exist without a general checked borrow contract. | [S1](#source-s1), [S6](#source-s6) |
| [F20](../features/f20.md) | partial | Finally provides scoped execution; GC/destructors do not imply a universal release guarantee. | [S3](#source-s3), [S5](#source-s5) |
| [F21](../features/f21.md) | language | Automatic collection with documented cycle collection. | [S5](#source-s5) |
| [F22](../features/f22.md) | partial | FFI extension accesses C shared libraries and structures; ffi.enable controls availability, not safety of pointer operations. | [S9](#source-s9) |
| [F23](../features/f23.md) | language | Exceptions and previous-exception chaining; cleanup may replace pending outcome. | [S3](#source-s3) |
| [F24](../features/f24.md) | partial | Runtime declarations reject some invalid kinds, not business invariants or complete effects/authority. | [S1](#source-s1) |
| [F25](../features/f25.md) | partial | Stackful fibers require scheduling/cancellation policy; they do not imply parallel tasks. | [S4](#source-s4) |
| [F26](../features/f26.md) | library | parallel extension supplies interpreter threads, channels and events; tasks prohibit yield, by-reference captures and class/function declarations. | [S11](#source-s11) |
| [F27](../features/f27.md) | unknown | Concurrency isolation/supervision depend on extensions/frameworks not established here. | unverified |
| [F28](../features/f28.md) | partial | Attributes and dynamic facilities exist; no general safe compile-time macros claimed. | [S6](#source-s6) |
| [F29](../features/f29.md) | language | Reflection inspects classes, methods, functions, extensions and doc comments; generated adapters still need explicit input validation. | [S12](#source-s12) |
| [F30](../features/f30.md) | partial | Manual lists I/O/database/crypto and web extensions; installed closure is deployment-specific. | [S6](#source-s6) |
| [F31](../features/f31.md) | tooling | Composer solves dependencies, installs lockfile versions and generates autoloading; platform constraints do not provision PHP/extensions and plugins retain caller authority. | [S7](#source-s7), [S8](#source-s8) |
| [F32](../features/f32.md) | tooling | PHPStan checks annotated relationships; PHPUnit provides xUnit testing distributed by PHAR or Composer. No formatter/debugger quality or execution claim. | [S15](#source-s15), [S10](#source-s10) |
| [F33](../features/f33.md) | partial | CLI/web embedding profiles exist in manual; no standalone AOT or performance qualification. | [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Reflection plus analyzer contracts and lock metadata provide structured tooling inputs; they do not make arbitrary generated code or package installation safe. | [S12](#source-s12), [S10](#source-s10), [S8](#source-s8) |

## Source S1

[Type declarations](https://www.php.net/manual/en/language.types.declarations.php)

Inspected: Runtime declarations, nullable/union/intersection types, callable limits and pass-by-reference boundary.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Traits](https://www.php.net/manual/en/language.oop5.traits.php)

Inspected: Explicit conflict resolution and aliasing.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Exceptions](https://www.php.net/manual/en/language.exceptions.php)

Inspected: Try/catch/finally result and exception precedence; user notes excluded.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Fibers](https://www.php.net/manual/en/language.fibers.php)

Inspected: Stackful suspension, resume/throw and destructor-version boundary; user notes excluded.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Garbage collection](https://www.php.net/manual/en/features.gc.php)

Inspected: Official collector documentation entry and cycle-collection scope.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Language reference](https://www.php.net/manual/en/langref.php)

Inspected: Syntax, type, control/function, class/interface, generator, namespace and metadata catalogue.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Composer basics](https://getcomposer.org/doc/01-basic-usage.md)

Inspected: Lock/update/install, platform dependencies and generated PSR-4 autoload mapping.

Limits: Selected documentary review, no runtime execution.

## Source S8

[Untrusted Composer packages](https://getcomposer.org/doc/faqs/how-to-install-untrusted-packages-safely.md)

Inspected: Plugins/scripts execute with caller authority; flags alone are not an untrusted repository sandbox.

Limits: Selected documentary review, no runtime execution.

## Source S9

[FFI extension](https://www.php.net/manual/en/book.ffi.php)

Inspected: C functions/structures and shared-library access; dangerous low-level facility controlled by ffi.enable.

Limits: Selected documentary review, no runtime execution.

## Source S10

[PHPStan generic PHPDocs](https://phpstan.org/blog/generics-in-php-using-phpdocs)

Inspected: Template inference, bounds, variance and generic generator signatures.

Limits: Historical2019 article with updated sections; external analyzer, not native runtime generics.

## Source S11

[parallel extension](https://www.php.net/manual/en/book.parallel.php)

Inspected: Interpreter-thread FIFO tasks, prohibited task operations, Future cancellation, Channel and Events.

Limits: Selected documentary review, no runtime execution.

## Source S12

[Reflection](https://www.php.net/manual/en/book.reflection.php)

Inspected: Runtime class/function/extension metadata and doc-comment inspection.

Limits: Selected documentary review, no runtime execution.

## Source S13

[Integer semantics](https://www.php.net/manual/en/language.types.integer.php)

Inspected: Signed platform-width integers, overflow promotion, intdiv and PHP 8.5 float-to-int warning changes.

Limits: Selected documentary review, no runtime execution.

## Source S14

[String representation](https://www.php.net/manual/en/language.types.string.php)

Inspected: Byte-string representation, indexing and Unicode extension/function distinctions.

Limits: Selected documentary review, no runtime execution.

## Source S15

[PHPUnit project](https://github.com/sebastianbergmann/phpunit)

Inspected: Maintainer README: xUnit purpose and PHAR/Composer distribution.

Limits: Detailed writing-tests manual fetch failed; this source establishes framework/distribution, not its complete semantics.

## Source S16

[Function arguments](https://www.php.net/manual/en/functions.arguments.php)

Inspected: Eager left-to-right arguments, by-value/by-reference calls, omitted defaults, named and variadic/unpacked calls.

Limits: Selected documentary review, no runtime execution.

## Source S17

[Generator overview](https://www.php.net/manual/en/language.generators.overview.php)

Inspected: Generator yield, forward-only Iterator implementation and avoiding full-array materialization; user-comment benchmarks excluded.

Limits: Selected documentary review, no runtime execution.

## Source S18

[Arrays](https://www.php.net/manual/en/language.types.array.php)

Inspected: Ordered-map representation, allowed keys, key coercions and overwrite examples.

Limits: Selected documentary review, no runtime execution.

## Source S19

[Class basics](https://www.php.net/manual/en/language.oop5.basic.php)

Inspected: Class properties/methods, readonly classes, single inheritance, override compatibility and renamed-parameter named-call failure.

Limits: Selected documentary review, no runtime execution.

## Source S20

[Anonymous functions](https://www.php.net/manual/en/functions.anonymous.php)

Inspected: Closure values and explicit use capture by value versus reference.

Limits: Selected documentary review, no runtime execution.
