# Nominal admission: reproduced defect and implementation direction

2026-09-06. Diagnostic probe:
`cargo run --locked --offline -p anvl-elaborate --example nominal_boundary_probe`.
This example prints observations; its exit status is not a passing safety test.

## Reproduction

A manually constructed verified SSA identity function declares an unregistered
nominal parameter/result. On W32 and W64 it accepts all four inputs with
`complete=true, invalid=None`:

- An empty record with an unrelated definition digest.
- Another definition digest with a different field count/type.
- A variant, including an arbitrary ordinal of 999.
- A logical box containing a boolean.

The public `verify`/`link_program`/`SsaInterpreter` path is exercised, not a mocked
predicate. The probe does not assert this behavior as desirable or freeze it as
conformance. Retained logs: `target/process-016/nominal-probe.log` and
`target/process-016/nominal-probe-ubuntu.log`.

## Root cause traced

`value_matches_type` accepts Record, Variant and LogicalBox for any nominal type.
CanonicalType stores a resolver symbol plus generic arguments; RuntimeValue stores
a definition digest and fields/payload. These are different identity domains.
Source record lowering can access `semantic.subject(symbol)` and checked field
ordinals, but VerifiedProgram retains only functions, target width and the limited
fallible-allocation RuntimeNominalSubjects. It has no general checked layout catalog.

The type checker's existing private pattern definitions already distinguish struct,
enum, opaque type, generic arity, fields and variant shapes. Its public
NominalDefinition storage validator is not a substitute: it checks storage cycles,
not complete runtime identity/variant admission.

## Next implementation and validation

Subsequent identity probing found that field type/name/count changes retain the
same current semantic subject. See `nominal-context-proposal.md` for reproduced
evidence, primary-source comparison, compatibility alternatives and the requested
authority decision. Subject equality alone is not a sufficient layout binding.

Prefer retaining checked nominal definitions and their semantic subject mapping
over guessing identity from strings or inventing a second declaration parser.
Bind this context to the exact program and target; validate constructors,
projections, call boundaries and runtime inputs against the same checked catalog.
Keep checks bounded, including recursive types, nested aggregates and generic
substitution. Unregistered or incomplete metadata must not imply verification.

Start with failing conformance tests derived from this probe, plus registered valid
record/variant controls, wrong-definition, wrong-kind, missing/extra/wrongly typed
fields, invalid ordinals, generic-argument mismatch and stale context controls.
Do not infer a catalog solely from whichever constructor happens to be present;
unused declarations and malicious constructors would make that circular.

This likely requires transporting existing checked information, not changing the
language's nominal semantics. Any stable schema/authority change discovered during
implementation must still be proposed for owner approval. No such change is
approved by this report.

## Checked-catalog preparation (not the admission fix)

The checker now retains its existing declaration catalog and exposes instantiated
record fields and enum variant shapes through `CheckedGraph::nominal_shape`.
This reuses the existing substitution implementation, rather than parsing or
inferring declarations again. Unknown symbols, wrong generic arity, rejected
graphs and excessive input/output type depth return no shape. Unit, tuple and
record variant payloads remain distinct. This API does not bind runtime digests
to checked symbols, and the SSA admission defect remains open.

The initial missing-API regression was retained in `nominal-catalog-red.log`.
Two catalog tests passed before a third depth test was introduced. Its first
fixture exceeded the input limit and was invalid as a test of output depth;
`nominal-depth-red.log` is retained but is not counted as compiler-defect evidence.
The corrected fixture fit the input limit and failed on the intended output check
in `nominal-depth-red-corrected.log` (SHA-256
`7fc56f30248c0fb7be8a1dae1cadf3094d27c3980def4f8e35442012d9f0b7bd`).
The same test passed after output validation in `nominal-depth-green.log`
(`25356b9f758a4d10b38a8ab54c64704abc4e3400cf1d08d096f8590b7929b73d`).

Final Windows type-checker suite: 113 tests passed in
`nominal-catalog-final-windows.log`
(`43c9ac071c1c8278e80dd256f6566daa1a98d869c746bc1a2db3d828206f9ab1`).
Strict all-target type-checker Clippy passed in `nominal-catalog-final-clippy.log`
(`f04f0437021e1a81f69ce3e90d91ecd62edc295d3c2d0dc95815a830b83c7b77`).
Final Ubuntu type-checker suite also passed 113 tests in
`nominal-catalog-final-ubuntu.log`
(`5cc205660b35329d38240af9dd78e5abde7a10065d797be2df926b54557d0604`).
All logs above are under `target/process-016/`. Input SHA-256 snapshot:

- `crates/anvl-type/src/lib.rs`: `a8933be2feb6d13094ef0153eee16bf5870027ed2d3abb5b30a6b47a76f5cb33`
- `crates/anvl-type/src/pattern.rs`: `31534a7ebb0d6b659b864ea79beff30ed4ac46a8f4c5f411a79c521ab5140508`
- `crates/anvl-type/tests/type_checking.rs`: `00d7462db0de11af2bcb9e407648d89fa7044d6cc1e7a3618aa6085fba79ff1e`

This is targeted qualification, not a finalized dependency-closure receipt.
Post-substitution depth checking does not establish an allocation/node budget for
instantiation. Full program binding, malformed runtime controls, recursive-type
resource checks, and aggregate requalification are still required.

## Scope limits

The current bounded source pipeline rejects record signatures and public record
exports; this probe uses the lower-level Rust SSA API. It establishes a type-admission
gap, not a demonstrated network attack or memory-safety exploit. No compiler fix,
full nominal qualification or public-export expansion is claimed yet.
