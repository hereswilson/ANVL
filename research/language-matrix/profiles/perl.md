# Perl research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/perl.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Perl 5 manuals; perldoc marks 5.44.0 (released 2026-07-15) as latest [S14,S16]. Class syntax, any/all and named signature parameters remain experimental; try/catch is accepted since 5.40 without finally; signatures are stable since 5.36. No installed interpreter was qualified. 2026-10-12 check: version and feature status refreshed; sort/search/dedup and exception evidence added; no execution.

[Source record](../records/perl.json)

## Design

Perl deliberately uses context and compact operations for practical data processing. Signatures and prototypes serve different runtime-binding versus compile-time-call roles, so syntactic similarity is not semantic identity. [S2](#source-s2), [S3](#source-s3)

## Implementation

Ithreads isolate interpreter state and make sharing explicit. Object destruction has its own failure policy and global shutdown order; do not infer Rust-like deterministic resource safety from reference counts. Native class syntax is explicitly experimental and lexically enabled, not a stable replacement for all blessed-reference code. [S4](#source-s4), [S6](#source-s6), [S8](#source-s8), [S12](#source-s12)

## Strengths

Dense text/binary transformations, flexible callable conventions and an early explicit treatment of untrusted data through taint mechanisms. [S3](#source-s3), [S5](#source-s5), [S7](#source-s7)

## Tradeoffs

Caller context can change consumption and retained memory. Argument aliasing and implicit foreach aliases can hide mutation; compact packing templates conceal boundary/encoding assumptions. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S5](#source-s5)

## Worked boundary

A scalar read requests one line while list context can read the rest of the stream. Updating a foreach alias updates its source element. A DESTROY exception warns instead of replacing the pending control flow. Carton's snapshot does not equal a self-contained interpreter: changing Perl/core-module versions can change the dependency closure. [S1](#source-s1), [S2](#source-s2), [S4](#source-s4), [S13](#source-s13)

## Alternatives

Compare explicit pull iteration and typed binary combinators with context-sensitive operations; explicit security grants and validators with taint-style provenance; scoped resource records with destructors.

## ANVL implications

B2/B3/B7 preserve consumed-input, byte-order and alias facts; B6 compares cleanup-failure contracts; B8 inspects whether explicit context lowers human/agent repair cost without needless verbosity.

## Experiment

Unrun: request one record from a long stream, mutate an iterated element, decode independently authored truncated bytes, and fail during cleanup. Literal consumption/byte/error histories must reject greedy reads, native-endian substitution and missing provenance before timing. For B9, replay a cached deployment under changed Perl/core-module versions and reject an unexplained closure change.

## AI native considerations

Hypothesis: high information density helps only when context is explicit to the agent. Measure total correct-task cost and review accuracy; taint information must not be interpreted as permission. [S2](#source-s2), [S7](#source-s7), [S9](#source-s9)

## Open questions

Advanced optional static type tooling and a durable-supervision framework are not qualified. Native class semantics are inspected but explicitly experimental; Carton reproducibility is conditional on interpreter/core modules and trusted build code. No runtime/native/AI performance measurements in this pass.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lexical bindings and context-sensitive scalar/list operations support direct imperative functions. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | language | Loops support explicit exits; foreach aliases the selected element, so writing its loop variable can mutate the source. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Lists/hashes and object representations; no static exhaustive variants established. | [S2](#source-s2), [S4](#source-s4) |
| [F04](../features/f04.md) | language | Arrays/hashes and reference-based structures; sort is a stable mergesort since 5.8.0, and List::Util adds first/uniq/any/all. | [S2](#source-s2), [S17](#source-s17), [S18](#source-s18) |
| [F05](../features/f05.md) | library | Pack/unpack describes binary fields; text operations remain context/encoding sensitive. | [S5](#source-s5) |
| [F06](../features/f06.md) | partial | Scalar numeric behavior; full decimal/vector precision requires library-specific review. | [S2](#source-s2) |
| [F07](../features/f07.md) | language | Subroutine references and closures. | [S3](#source-s3) |
| [F08](../features/f08.md) | partial | List operations/stream reads exist; context can eagerly consume all input. | [S2](#source-s2) |
| [F09](../features/f09.md) | partial | Signatures (stable since 5.36) provide defaults/slurpy parameters; 5.44 adds experimental named signature parameters. Prototypes are different compile-time rules; experimental class param fields offer named constructor arguments. | [S3](#source-s3), [S12](#source-s12), [S14](#source-s14), [S15](#source-s15) |
| [F10](../features/f10.md) | partial | Traditional blessed references coexist with experimental native classes whose lexical fields are private and initialized per instance. | [S4](#source-s4), [S12](#source-s12) |
| [F11](../features/f11.md) | partial | Package methods use conventional receivers; experimental native methods have implicit self and generated reader/writer facilities. | [S4](#source-s4), [S12](#source-s12) |
| [F12](../features/f12.md) | partial | Objects dispatch through packages and method conventions; dynamic protocol reuse is not checked interface/trait constraints. | [S4](#source-s4) |
| [F13](../features/f13.md) | language | Method lookup dispatches on the blessed object's package; dynamic collections can hold different receiver implementations. | [S4](#source-s4) |
| [F14](../features/f14.md) | partial | Traditional package inheritance and experimental single-base native classes coexist; inherited methods do not grant direct access to base lexical fields. | [S4](#source-s4), [S12](#source-s12) |
| [F15](../features/f15.md) | unknown | Static interfaces/generic relations require separate ecosystem/tool review; dynamic reuse is not equivalent. | unverified |
| [F16](../features/f16.md) | unknown | Static interfaces/generic relations require separate ecosystem/tool review; dynamic reuse is not equivalent. | unverified |
| [F17](../features/f17.md) | unknown | Static interfaces/generic relations require separate ecosystem/tool review; dynamic reuse is not equivalent. | unverified |
| [F18](../features/f18.md) | partial | Packages provide namespaces; dependency resolution is external. | [S4](#source-s4) |
| [F19](../features/f19.md) | partial | References/argument aliases are observable, not general checked borrowing. | [S1](#source-s1), [S3](#source-s3) |
| [F20](../features/f20.md) | partial | DESTROY exists; global destruction ordering and cleanup error policy limit guarantees. | [S4](#source-s4) |
| [F21](../features/f21.md) | partial | Reference counting reclaims zero-count objects; strong cycles need explicit weakening/breaking and weak references can become undef. | [S8](#source-s8) |
| [F22](../features/f22.md) | partial | C embedding exposes interpreter allocation, initialization and teardown; multiple interpreters require correct current context and trusted native integration. | [S10](#source-s10) |
| [F23](../features/f23.md) | partial | die with eval or the try/catch feature (accepted in 5.40 when no finally block is used; finally remains experimental); DESTROY failures are treated separately. No typed checked recovery. | [S3](#source-s3), [S4](#source-s4), [S14](#source-s14) |
| [F24](../features/f24.md) | partial | Taint tracks selected untrusted flows; not a complete authority/effect system. | [S7](#source-s7) |
| [F25](../features/f25.md) | partial | Ithreads create independently scheduled interpreters; they do not imply structured cancellation/lifetime. | [S6](#source-s6) |
| [F26](../features/f26.md) | library | Interpreter threads isolate ordinary state and require explicit sharing/synchronization for shared values. | [S6](#source-s6) |
| [F27](../features/f27.md) | unknown | Selected sources do not establish this complete capability bundle; retain as an explicit review question, not absence. | unverified |
| [F28](../features/f28.md) | partial | Prototypes and compile-time attributes can influence call compilation; arbitrary compile-time behavior is not safe staging by default. | [S3](#source-s3) |
| [F29](../features/f29.md) | partial | Package symbol/method lookup supports dynamic adaptation; reflection does not establish static callable constraints. | [S3](#source-s3), [S4](#source-s4) |
| [F30](../features/f30.md) | partial | Filehandle/input/process-security mechanisms; full standard service library not audited. | [S2](#source-s2), [S7](#source-s7) |
| [F31](../features/f31.md) | tooling | CPAN distributes packages; Carton snapshots dependencies and deployment mode forbids resolver fallback. Cached bundles still require a compatible complete Perl installation. | [S11](#source-s11), [S13](#source-s13) |
| [F32](../features/f32.md) | tooling | strict/warnings and the source debugger expose errors, breakpoints and backtraces; source must compile before debugging. | [S9](#source-s9) |
| [F33](../features/f33.md) | partial | A C host can embed the Perl interpreter; runtime and extension ABI/lifecycle remain part of deployment, not freestanding generated native code. | [S10](#source-s10) |
| [F34](../features/f34.md) | partial | Source diagnostics, explicit taint provenance and debugger state aid repair; context-sensitive aliases and trusted install/build code remain hazards. | [S9](#source-s9), [S7](#source-s7), [S11](#source-s11) |

## Source S1

[Syntax](https://perldoc.perl.org/perlsyn)

Inspected: Declarations/control and foreach alias behavior.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Data](https://perldoc.perl.org/perldata)

Inspected: Scalar/list context, arrays/hashes and context-driven input consumption.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Subroutines](https://perldoc.perl.org/perlsub)

Inspected: Closure/function surface, signatures, prototypes and alias/copy distinction.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Objects](https://perldoc.perl.org/perlobj)

Inspected: Package/object methods, DESTROY error treatment and global destruction ordering.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Packing](https://perldoc.perl.org/perlpacktut)

Inspected: Field templates and portable binary layout; inherited 2026-09-29 length/greedy-field reading.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Threads](https://perldoc.perl.org/perlthrtut)

Inspected: Interpreter-local thread model and explicit sharing.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Security](https://perldoc.perl.org/perlsec)

Inspected: Taint mechanism and build/configuration scope.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[References](https://perldoc.perl.org/perlref)

Inspected: Reference counts, unreclaimed strong cycles and weak-reference invalidation.

Limits: Selected documentary review, no runtime execution.

## Source S9

[Debugger](https://perldoc.perl.org/perldebug)

Inspected: strict/warnings and source debugger, breakpoint/backtrace capabilities and compile-before-debug boundary.

Limits: Selected documentary review, no runtime execution.

## Source S10

[Embedding](https://perldoc.perl.org/perlembed)

Inspected: Interpreter initialization/destruction, C host lifecycle, multiple contexts and untrusted code hazards.

Limits: Selected documentary review, no runtime execution.

## Source S11

[CPAN client](https://perldoc.perl.org/CPAN)

Inspected: Fetch/build/install, bundles, checksum/signature configuration and explicit security warnings.

Limits: CPAN.pm2.38 manual contains historical operational advice; not proof of modern hermetic lock resolution.

## Source S12

[Experimental native classes](https://perldoc.perl.org/perlclass)

Inspected: Lexical fields, generated constructors, named param defaults, accessors, single inheritance and explicit experimental/incomplete status.

Limits: Rolling Perl 5.44-era documentation; not a stability promise or executed reproduction of its known issues.

## Source S13

[Carton deployment](https://metacpan.org/pod/Carton)

Inspected: Author-maintained POD: cpanfile snapshot, deployment mode, cached bundle, interpreter/core-module compatibility boundaries.

Limits: Selected documentary review, no runtime execution.

## Source S14

[perlexperiment (5.44.0 listing)](https://perldoc.perl.org/perlexperiment)

Inspected: Fetched 2026-10-12 with 5.44.0 marked Latest: class syntax experimental since 5.37.9; try/catch accepted in 5.40 without finally, finally still experimental; signatures accepted in 5.36; any/all experimental since 5.41.7; named signature parameters experimental since 5.43.5.

Limits: Status catalogue, not full semantics; no interpreter run.

## Source S15

[perl5440delta](https://www.mankier.com/1/perl5440delta)

Inspected: Fetched 2026-10-12: 5.44.0 core enhancements (experimental named signature parameters, multi-variable foreach with reference aliases, enhanced_xx), class fixes, incompatible changes and deprecations.

Limits: Third-party man-page mirror of the core perldelta; the class feature status is taken from perlexperiment instead.

## Source S16

[perl5440delta on MetaCPAN (version list)](https://metacpan.org/release/BOOK/perl-5.45.3/view/pod/perl5440delta.pod)

Inspected: Version list: 5.44.0 released by LEONT on 2026-07-15 (RCs 2026-06-23 and 2026-07-08); development 5.45.3 on 2026-09-24.

Limits: Page body did not render; used only for release dates.

## Source S17

[perlfunc sort](https://perldoc.perl.org/functions/sort)

Inspected: Stable mergesort since 5.8.0, returned aliases into the original list, comparator obligation and ill-defined results for inconsistent comparators, NaN with <=>, precomputed-key examples.

Limits: Rolling 5.44-era perldoc; no complexity bound stated; no execution.

## Source S18

[List::Util](https://perldoc.perl.org/List::Util)

Inspected: List::Util 1.70 as shipped in perldoc: first (undef when none), uniq/uniqnum/uniqstr keep first occurrences in order, any/all, reductions.

Limits: Module documentation; the page does not itself state core-inclusion history.
