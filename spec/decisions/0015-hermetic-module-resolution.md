# Decision 0015: hermetic deterministic module resolution

- Status: accepted
- Date: 2026-08-09
- Scope: M1B-001 module graph, imports, visibility, symbol IDs, and scoped identifier security
- Core source semantics changed: no; contradictory and previously undefined development-candidate resolution details are made testable without replacing a defined alternative
- Amended by: Decision 0016 package-instance tuple correction

## Context

The guide required a build-assigned module path, explicit named imports,
private-by-default declarations, public re-exports, normalized-name uniqueness,
and content-derived symbol IDs. Its example and NAM-002 allowed an alias on an
ungrouped import, while the EBNF/parser only admitted aliases inside groups.
It also did not say how modules reach the resolver,
how an ungrouped path divides module and symbol segments, whether one module can
span files, how re-export cycles settle, which declaration-kind bytes enter a
symbol ID, or how its promised scoped Unicode-security check behaves. Those
gaps could produce incompatible compilers while all claimed the same rules.

M1B-001 needs the smallest complete contract that is hermetic, deterministic,
safe on adversarial graphs, and usable by later package, incremental, and agent
layers without embedding filesystem policy in the language resolver.

## Evidence and alternatives

- Rust's Reference models modules as logical namespaces, imports as bindings,
  `pub use` as re-export, and reports ambiguous or cyclic imports. Canonical
  item identity is independent of an import alias.
- rustc's DefPathHash derives cross-session definition identity from stable
  logical paths rather than process-local indices.
- Go demonstrates deterministic explicit imports and multi-file packages, but
  its imports are file-scoped and its package model does not directly answer
  ANVL's module-fragment visibility and collision questions.
- UTS #39 defines reproducible confusable skeletons. UTS #55 warns that naive
  context-free mixed-script diagnostics for programming identifiers create
  false positives and recommends actionable, scope-aware analysis.
- The RustCrypto SHA-2 implementation is small, pure Rust, permissively
  licensed, no_std-capable, version-pinned, and avoids a bespoke cryptographic
  primitive. Its historical 0.9.7 AVX2-miscomputation advisory is patched from
  0.9.8 onward and is not present in the selected 0.11.0 release.

The locked normal dependency graph added by SHA-2 contains nine registry
packages across Windows and Linux targets; every recorded license is MIT,
Apache-2.0, or their compatible disjunction. A temporary pinned
`cargo-audit` 0.22.2 run on 2026-08-09 loaded 1,198 current RustSec advisories
and reported no vulnerability among the complete 17-package workspace lockfile.
The temporary executable was removed after the run.

| Approach | Result | Reason |
| --- | --- | --- |
| Discover source files or dependencies inside the resolver | Rejected | Ambient filesystem, environment, and network state would make results non-hermetic and entangle future package policy. |
| One explicit source per logical module in Core-0 | Selected | It closes import scope and duplicate-declaration behavior with the smallest deterministic model. Explicit fragments can be added later if proof applications justify them. |
| Multi-file module fragments now | Deferred | File-local versus module-wide imports, diagnostics, initialization, and edit invalidation need design and evidence not supplied by M1B-001. |
| Reject every module dependency cycle | Rejected | Name resolution has no runtime initialization semantics; declaration collection and fixed-point re-exports can resolve useful cyclic references deterministically. |
| Collect declarations first, then settle public re-exports with a deterministic dependency worklist | Selected | It computes the required fixed point without source-order dependence or repeated whole-graph scans; grounded cycles work and ungrounded cycles fail predictably. |
| Hand-written SHA-256 | Rejected | The algorithm is security-sensitive commodity code with a maintained, audited ecosystem implementation. |
| Stale or license-incompatible Unicode helper crate | Rejected | Reviewed candidates used Unicode 16 or older data, or GPL licensing, while Core-0 pins Unicode 17 and Apache-2.0 distribution. |
| Vendor exact Unicode 17 authority data and implement the small Stage-0 skeleton | Selected | Offline builds can verify exact bytes and no dependency can silently change the security profile. |
| Full UTS #55 lexical and bidi-confusability engine now | Deferred | It is materially broader and requires a differential corpus; Stage-0 records its narrower same-scope guarantee honestly. |

### Resolution-strategy experiment

The focused release-mode experiment used the same 128-module, 127-re-export
chain in both favorable and adverse canonical dependency order, with 51
resolver-only timing samples after parsing. A repeated full-graph fixed-point
scan measured 0.693 ms median forward and 5.160 ms reverse. The selected
ordered dependency worklist measured 0.665 ms forward and 0.862 ms reverse
while producing identical focused and portable-conformance results. The
worklist therefore replaced the scan before acceptance. These Windows x86-64
figures are an implementation baseline, not a portable regression threshold.

## Contract

1. Resolution is a pure operation over a finite explicit graph. Package
   discovery, dependency authorization, file layout, and graph construction
   belong to later orchestration layers.
2. Core-0 permits one build-accepted source per unique pair of exact package
   instance ID and package-local canonical module path. Module paths are
   lowercase ASCII metadata identifiers joined by `::`; a present declaration
   must match. Package IDs are nonempty opaque UTF-8 without U+0000 and denote
   exact immutable authorized instances, not lineage or source aliases. Invalid
   graph metadata and limits are library errors with no partial result.
3. Paths are absolute in that graph. They select a same-package module first;
   until package orchestration supplies governed source-local aliases, a sole
   external module-path match is the compatibility bridge and multiple matches
   are unresolved. For `use a::b::C`, `a::b` is the module
   and `C` the symbol. For `use a::b::{C, D as E}`, `a::b` is the module. A
   one-segment ungrouped use has no module prefix and is unresolved. The EBNF
   admits the already-documented ungrouped form `use a::b::C as D;`.
4. All declarations are collected before imports. Public re-exports settle in
   canonical order to a fixed point. Re-export aliases retain the original
   declaration ID. Ungrounded cycles and missing names emit N2001.
5. Private declarations never cross their defining module. Duplicate import
   bindings emit N2003; declaration duplicates and declaration/import
   collisions emit N2002; module mismatch and private access use N2004 and
   N2005.
6. Symbol IDs use the exact TSG-005 encoding and closed kind strings. They do
   not depend on source order, coordinates, import aliases, or session state.
7. Distinct declaration spellings in one module scope that share the pinned
   Unicode 17 internal skeleton emit warning N2006. NFC alone controls identity;
   the warning does not alias or reject names. Stage-0 does not claim the newer
   bidi-skeleton or complete UTS #55 analysis.
8. The resolver charges fixed limits for modules, declarations, imports,
   operations, diagnostics, and relevant text bytes. Identical input and limits
   select the same complete result or stable error.

## Consequences

The compiler gains a narrow resolution boundary suitable for deterministic
tests, package-manager injection, parallel analysis, stable caches, and
machine-readable agent evidence. The one-file rule and security scope are
explicitly temporary boundaries rather than accidental implementation facts.
Representative programs and measurements must justify module fragments, more
complex graph policy, or broader source-security analysis.
