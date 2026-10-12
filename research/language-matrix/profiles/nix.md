# Nix research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/nix.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Nix 2.34.9 reference for the original cells; the current CppNix line is 2.35 (2.35.0 released 2026-06-22, manual 2.35.2), whose builtins and flake pages were rechecked; nix flake is still marked experimental [S9,S10,S11]. Lix, an independent variant claiming compatibility with Nix expressions, is not covered [S12]. 2026-10-12 check: no corrections; sorting, partition, ordered attribute names and abort/throw evidence added; no execution.

[Source record](../records/nix.json)

## Design

A lazy functional configuration language describes dependency graphs instead of sequencing application actions. It is a tooling comparator, not a substitute for ANVL's general-purpose runtime.

## Implementation

Evaluation produces derivation descriptions; builders execute separately. Lazy weak-head evaluation detects self-demand cycles separately from excessive call depth [S3](#source-s3), [S6](#source-s6). Configured Boehm builds expose heap tuning and allocation/call statistics; disk-store GC is distinct [S7](#source-s7).

## Strengths

Explicit dependency closure and reproducible tool identity directly address stale environments and agent-repair evidence drift.

## Tradeoffs

Laziness delays type/error discovery. Pure expression semantics do not alone constrain arbitrary builder effects, and experimental CLI stability must be tracked.

## Worked boundary

An attribute set can reach weak-head normal form while retaining a failing field, so shallow tryEval is not deep validation [S8](#source-s8). A signature or content hash establishes a trust/identity condition, not permission to run arbitrary build behavior; trust overrides must be recorded [S4](#source-s4).

## Alternatives

Compare a simpler manifest plus exact lockfile and sandboxed runner with full Nix evaluation; compare Dhall-style typed total configuration for bounded policy surfaces.

## ANVL implications

B8/B9/B10: retain immutable tool/dependency identities and explicit environment closure as F31/F34 hypotheses. Do not add a new embedded configuration language merely to copy Nix.

## Experiment

Unrun B8/B9 proposal: freeze a tiny tool closure, vary ambient PATH/network/locale, trusted-cache settings and an unlocked input; include shallow success with a failing nested field. Unexpected artifact/authority drift falsifies the contract. Use independent hashes/access logs, bounded process memory/time, and cold versus warm cost measurements.

## AI native considerations

Hypothesis: captured tool closures reduce irreproducible agent fixes; agents must not approve untrusted flake configuration or hide sandbox fallback.

## Open questions

Scoped documentary review now covers evaluation, memory controls and cache trust. Exact release source tag lookup failed; selected binaries, resource cutoffs, cross-platform builds and cache-security enforcement still require pinned execution. No universal package or hostile-input security audit is claimed.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Let/functions/arithmetic/conditionals, with immutable bindings. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | partial | Recursive functions and mapping replace statement loops. | [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Attribute sets and destructuring; no statically exhaustive variants. | [S2](#source-s2) |
| [F04](../features/f04.md) | language | Lists and attribute sets provide immutable aggregate data; attrNames is alphabetically sorted, and builtins.sort is stable under a strict-weak-order comparator. | [S1](#source-s1), [S2](#source-s2), [S10](#source-s10) |
| [F05](../features/f05.md) | partial | Interpolation plus built-in match/split/replaceStrings; string context carries dependencies, not arbitrary binary/Unicode processing. | [S1](#source-s1), [S8](#source-s8) |
| [F06](../features/f06.md) | partial | 64-bit signed integers and floats, not full numeric domains. | [S2](#source-s2) |
| [F07](../features/f07.md) | language | First-class curried functions and closures. | [S1](#source-s1), [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Lazy values; lists are strict in length, unlike general infinite streams. | [S1](#source-s1), [S2](#source-s2), [S6](#source-s6) |
| [F09](../features/f09.md) | language | Attribute-pattern arguments support defaults and ellipsis. | [S2](#source-s2) |
| [F10](../features/f10.md) | partial | Closures and callable attrsets support composition, not conventional encapsulated classes. | [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Closures and callable attrsets support composition, not conventional encapsulated classes. | [S2](#source-s2) |
| [F12](../features/f12.md) | partial | Dynamic function/attribute protocols; no static interface conformance. | [S1](#source-s1), [S2](#source-s2) |
| [F13](../features/f13.md) | partial | Dynamic function/attribute protocols; no static interface conformance. | [S1](#source-s1), [S2](#source-s2) |
| [F14](../features/f14.md) | partial | Attribute merge/inherit is composition, not class implementation inheritance. | [S2](#source-s2) |
| [F15](../features/f15.md) | absent | Core dynamic typing provides no static generic/union/advanced-type checking. | [S1](#source-s1) |
| [F16](../features/f16.md) | absent | Core dynamic typing provides no static generic/union/advanced-type checking. | [S1](#source-s1) |
| [F17](../features/f17.md) | absent | Core dynamic typing provides no static generic/union/advanced-type checking. | [S1](#source-s1) |
| [F18](../features/f18.md) | partial | File imports and lexical attributes compose modules; package visibility is not a static module contract. | [S2](#source-s2), [S5](#source-s5) |
| [F19](../features/f19.md) | partial | Immutable values prevent in-language mutation; no native borrow/lifetime contract. | [S1](#source-s1) |
| [F20](../features/f20.md) | not_applicable | Configuration expressions do not own ordinary application resource handles; builders are separate programs. | [S1](#source-s1), [S3](#source-s3) |
| [F21](../features/f21.md) | partial | Configured evaluators can use Boehm GC; initial heap tuning trades memory for collection work. Store garbage collection is a separate subsystem. | [S7](#source-s7), [S4](#source-s4) |
| [F22](../features/f22.md) | not_applicable | Raw-pointer/freestanding code belongs to described builders, not this configuration language. | [S1](#source-s1), [S3](#source-s3) |
| [F23](../features/f23.md) | partial | Null/defaults and shallow tryEval results; tryEval catches only throw/assert errors, never abort, and deepSeq forces nested evaluation. This is not typed application failure or catch-all recovery. | [S1](#source-s1), [S2](#source-s2), [S8](#source-s8), [S10](#source-s10) |
| [F24](../features/f24.md) | partial | Pure values and controlled build sandbox configuration; sandbox exceptions/defaults matter. | [S1](#source-s1), [S4](#source-s4) |
| [F25](../features/f25.md) | not_applicable | These application runtime contracts belong to builders/services, not Nix expression evaluation. | [S1](#source-s1), [S3](#source-s3) |
| [F26](../features/f26.md) | not_applicable | These application runtime contracts belong to builders/services, not Nix expression evaluation. | [S1](#source-s1), [S3](#source-s3) |
| [F27](../features/f27.md) | not_applicable | These application runtime contracts belong to builders/services, not Nix expression evaluation. | [S1](#source-s1), [S3](#source-s3) |
| [F28](../features/f28.md) | partial | Expressions generate build descriptions/text; not hygienic target-language AST macros. | [S1](#source-s1), [S3](#source-s3) |
| [F29](../features/f29.md) | partial | typeOf, isAttrs and attrNames inspect values; dynamic callable sets remain unchecked by a static shape system. | [S2](#source-s2), [S8](#source-s8) |
| [F30](../features/f30.md) | partial | Store/file/build operations; general host APIs run in builder tools. | [S1](#source-s1), [S3](#source-s3) |
| [F31](../features/f31.md) | tooling | Flakes (still marked experimental in 2.35.2) lock input graphs with narHash; non-content-addressed cache objects normally require trusted signatures. Trust overrides and content-address exceptions are distinct. | [S5](#source-s5), [S4](#source-s4), [S11](#source-s11) |
| [F32](../features/f32.md) | partial | REPL/checks, assertion traces and allocation/call profiling; third-party editor/formatter behavior is not qualified. | [S2](#source-s2), [S5](#source-s5), [S7](#source-s7) |
| [F33](../features/f33.md) | tooling | Derivations select target system and builder/output closure; portability depends on those dependencies. | [S3](#source-s3) |
| [F34](../features/f34.md) | partial | Inspectable immutable inputs support reproducible tool environments; not autonomous repair correctness. | [S3](#source-s3), [S5](#source-s5) |

## Source S1

[Language overview](https://nix.dev/manual/nix/2.34/language/)

Inspected: Domain, laziness, dynamic typing, functional values and data dependencies.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Syntax and semantics](https://nix.dev/manual/nix/2.34/language/syntax)

Inspected: Attributes, functions/defaults, assertions, recursive values, numeric and path literals.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Derivations](https://nix.dev/manual/nix/2.34/language/derivations)

Inspected: Builder/system/inputs/output closures and evaluation versus build process.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Configuration reference](https://nix.dev/manual/nix/2.34/command-ref/conf-file.html)

Inspected: Sandbox modes/platform defaults/fallback; pure/restricted evaluation; require-sigs, trusted caches/users and build/call-depth controls.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Flakes](https://nix.dev/manual/nix/2.34/command-ref/new-cli/nix3-flake.html)

Inspected: Experimental status, locked input graph, NAR hashes and flake configuration approval.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Evaluation semantics](https://nix.dev/manual/nix/2.34/language/evaluation.html)

Inspected: Weak-head normalization, unspecified evaluation order, cycle detection versus call-depth failure.

Limits: Nix 2.34.9 documentation, not an executed evaluator audit.

## Source S7

[Evaluator environment and profiling](https://nix.dev/manual/nix/2.34/command-ref/env-common.html)

Inspected: Conditional Boehm GC configuration, initial heap tradeoff, allocation/call statistics and environment inputs.

Limits: Documents configured builds; it does not establish this machine's build or a peak-process memory bound.

## Source S8

[Built-in function reference](https://nix.dev/manual/nix/2.34/language/builtins.html)

Inspected: Text/regex operations, type/attribute inspection, fold/map, tryEval/deepSeq and import/input operations.

Limits: Selected built-ins, not every Nixpkgs library or third-party editor.

## Source S9

[Nix 2.35 release notes](https://nix.dev/manual/nix/latest/release-notes/rl-2.35.html)

Inspected: Fetched 2026-10-12: 2.35.0 released 2026-06-22 (manual 2.35.2); getFlake path values, lazier fetchers, primop complexity docs, content-addressed build-trace and socket changes.

Limits: Release notes do not state the stability tier of flakes; no execution.

## Source S10

[Built-in functions, Nix 2.35.2 manual](https://nix.dev/manual/nix/latest/language/builtins.html)

Inspected: abort versus throw, tryEval scope (throw/assert only, shallow), sort (stable, strict weak ordering, unspecified reordering on violation), partition, attrNames ordering, elem, genList, groupBy, listToAttrs duplicates, any/all short-circuit, deepSeq, addErrorContext.

Limits: CppNix rolling "latest" manual (2.35.2); no evaluator run.

## Source S11

[nix flake command, Nix 2.35.2 manual](https://nix.dev/manual/nix/latest/command-ref/new-cli/nix3-flake.html)

Inspected: Experimental-program warning for nix flake; flake.lock dependency graph with narHash per locked input.

Limits: Command reference; no lock replay executed.

## Source S12

[Lix home page](https://lix.systems/)

Inspected: Lix described as an independent variant of the Nix package manager, "fully compatible with existing Nix expressions".

Limits: Self-description; Lix behavior is not covered by this record.
