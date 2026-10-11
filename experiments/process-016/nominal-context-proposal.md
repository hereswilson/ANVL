# Nominal validation context: owner review required

Status: proposed, not approved or implemented. 2026-09-06, PROCESS-016.
This is an investigation/proposal, not a new accepted decision or permission to
change semantic hashing, schemas, frozen evidence or accepted API behavior.

## New evidence changes the implementation direction

`nominal_layout_identity_probe` compiles four private unused record declarations:
`Item { value: u32 }`, `Item { value: bool }`, `Item { other: u32 }`, and
`Item { value: u32, extra: u32 }`, with the same simple main function.
Every nominal subject is
`6a252e5ab6ea7c07cdc2fee762483b09ca952e1b03203e6d83db689400d53814`
on both W32/W64 and both Windows/Ubuntu. This is omitted layout information in
the current materialization, not evidence of a cryptographic hash collision.
The diagnostic reports observations; success exit status is not a safety pass.

Reproduction: `cargo run --locked --offline -p anvl-elaborate --example nominal_layout_identity_probe`.
SHA-256 logs under `target/process-016/`:

- Windows `nominal-layout-identity-windows.log`: `c84cfc981aa8a7bc8b332248e650ec3e06b36f55184448f6cdeb3c58dfe53315`.
- Ubuntu `nominal-layout-identity-ubuntu.log`: `2780c68828b384caced11783baf0af61272a5f0b041cd80c2ab80980f63279df`.
- Probe source: `7f7743f6113e006eabfcca257b2b555c4843e4b976b5b9aa30c460e3e39d5426`.

`materialize_checked_modules` currently builds the nominal declaration root and
signature from CanonicalType and contained expressions, without complete field
declarations. `BuildGraph::subject` therefore cannot alone establish layout
freshness. `VerifiedProgram` also lacks a checked nominal catalog. Raw SSA record
construction, field projection and variant construction checks do not validate
the full declared shape. Fixing entry input checks alone would leave these paths
open. A local search found 37 matching lines for linker/lowering uses/declarations
in Rust under crates/experiments; this is an impact inventory, not 37 unique callers.

## Primary-source comparison

WebAssembly's validation algorithm uses a module type context and checks structure
operations against those type definitions; it represents recursive types as
graphs. This supports context-based validation rather than inferring declarations
from executed constructors. It does not prescribe ANVL's nominal identity or
hashing policy. [WebAssembly validation algorithm](https://webassembly.github.io/spec/core/appendix/algorithm.html).

LLVM explicitly distinguishes parse acceptance from well-formed IR and provides a
verification pass, including checks after transformations. That supports maintaining
an independent SSA verification boundary, not accepting frontend success as proof
that arbitrary IR is valid. LLVM is not being cited as a runtime sandbox or proof
of ANVL's higher-level nominal semantics. [LLVM well-formedness](https://www.llvm.org/docs/LangRef.html#well-formedness).

These sources were inspected on 2026-09-06. The recommendation below is an ANVL
design inference informed by them and the local experiments, not a copied design
or external certification.

## Options and recommendation

| Option | Benefit | Cost / unresolved risk |
| --- | --- | --- |
| Check only runtime kind or infer layouts from constructors | Small change | Does not establish declaration identity; malformed or absent constructors can define the alleged truth. Reject. |
| Carry complete checked context, leave persistent nominal identities unchanged | Can enforce in-process shapes without immediately changing hashes | Requires exact opaque snapshot binding; current subjects cannot validate cross-snapshot identity. Does not resolve persistent semantic identity/metadata completeness. Useful interim mechanism only with explicit limits. |
| Complete checked context plus a versioned, shape-sensitive nominal identity contract | Addresses stale layout binding and validates constructors, projections, calls and inputs against one declaration source | Compatibility change: nominal fixtures/receipts and affected APIs must migrate and be requalified; hashing/metadata details require authority review. Recommended direction. |

Request owner approval to prepare and implement the third direction through an
explicit reviewed authority patch, not to silently mutate the current digest
algorithm. The exact canonical transcript/version and migration rules must be
written and reviewed before implementation changes their meaning.

The contract should include nominal kind, generic arity, ordered declared fields
and types, enum variants/payload kinds and the relevant dependency closure.
Specify normalized names and recursion deterministically; source whitespace must
not become accidental semantic identity. Target-specific layout context must not
be confused with target-independent declaration identity. Full source snapshot
binding must prevent mixing checked and semantic graphs even when old subjects
match. Do not treat a supplied public map as evidence of checked provenance.

## Implementation/acceptance sequence after the authority decision

1. Freeze shape-change, stale-context, wrong-target and same-semantics controls;
   demonstrate intended failures before changing governed behavior.
2. Retain/bind the checker catalog during semantic materialization. Reject missing
   or mismatched metadata; preserve generic substitution and bounded recursive
   validation. Define budgets before expansion, not just after allocation.
3. Require context when linking programs using nominal operations/types. Keep
   context-free primitive programs supported; raw nominal callers must supply the
   governed context or fail validation. Do not reject all valid record programs
   and call the defect fixed. Audit all linker/lowerer/backend consumers.
4. Validate record/variant construction, field/variant projections, patterns,
   calls and external inputs using the same bound declaration context. Cover
   unknown/missing/extra/wrong-kind fields, duplicate ordinals, invalid variants,
   generic mismatches, boxes and nested/recursive aggregates. Valid controls must
   still pass; limits/errors must remain deterministic across target widths.
5. Preserve historical identity campaigns; record explicit versioned migration,
   rebuild current artifacts and requalify affected Windows/Ubuntu/native/Wasm
   paths, performance gates, receipts and full integration. No blind hash refresh.

## Approval boundary

PROCESS-016 currently forbids semantic/public-schema changes. The demonstrated
gap does not override that constraint. No accepted rule, hash domain, schema,
native input pin or CI artifact policy is changed by this proposal. Public record
exports already remain rejected in the bounded source pipeline. This finding is
not a demonstrated external exploit, and the existing nominal admission defect
remains open until the actual replacement is implemented and qualified.
