# Affine match ingress qualification

2026-09-06, PROCESS-016. The source elaborator does not yet expose match in the
bounded source pipeline. This test exercises the existing executable-graph to SSA
lowering path; it does not add source features or approve new semantics.

## Reproduction and fix

An outer affine text value moved in either exclusive match arm executes correctly
in the reference interpreter but originally failed SSA lowering with
`Verification(Invalid(Ownership))`. `compile_match` emitted empty incoming edges
and reused the original affine SSA identity across arms. SSA ownership verification
correctly rejected those missing ownership transfers.

The fix passes live outer affine bindings as explicit block parameters/edge
arguments into each arm, each fallback test and guarded body. Guard-false edges
carry the corresponding live bindings into the same fallback parameters as a
failed pattern test. `compile_if` now shares this transfer helper instead of a
second inline implementation. The verifier is unchanged. Missing/consumed guard
bindings do not silently get recreated; lowering still fails closed.

The initial same-command red/green test is
`cargo test --locked --offline -p anvl-ssa --test ssa_execution match_transfers_outer_affine_text_to_exclusive_arms`.
All logs below are under `target/process-016/` (SHA-256):

- `match-affine-red.log`: exit 101, `75098d4733e42d99cb8ef6e9a6fef7225d2de72131365c40ed953fe14d5951cc`.
- `match-affine-green.log`: exit 0, `9c55287cdede26bc4c14cd28a1b22d5d801d31e239befdabc300278bd0c7a417`.

## Expanded controls and validation

The test covers 24 combinations: W32/W64, either scrutinee value, no guard or a
true/false guard, and valid move versus invalid use after the match. Valid cases
must return the independently expected text and have full reference/SSA semantic
observation equality; invalid reuse must be incomplete in the reference engine
and fail lowering. Guards were first constants, then strengthened to compare the
live text non-consumingly before transferring it to body/fallback.

The first expanded test had an incorrect Rust optional block-tail fixture. Its
compile failure is preserved in `match-affine-expanded.log`, not represented as
compiler-defect evidence. The corrected version passed in
`match-affine-expanded-corrected.log`
(`3bd07f84469366b60591d008daf8e2b5aa2b4a018d9583acc66b100742d0a45b`).

Both full affected suites passed 118 tests before the guard-strengthening edit:

- Windows `match-affine-suite-windows.log`: `3e79e7a1e77fdac4da78bb781beae3e77dfdc784928b34d79e6c227645822c1d`.
- Ubuntu `match-affine-suite-ubuntu.log`: `64e9a480f200846ea87b0f2dab74774157b36fb7f7cbad4a37e2ce84c0f8f5bd`.

Final strengthened test passed Windows in `match-affine-reading-guard.log`
(`bfec1076fa37eed21dfa0ee0dd195037be3fd5d38eab0fa3bc07e107056e934b`).
It also passed Ubuntu in `match-affine-reading-guard-ubuntu.log`
(`e3d2861545fdaca83cf65d3d83bf66d85e36ce9ad8284047f0a2d411a9c5d49d`).
The only production edit after full suites was restoring the existing Clippy
annotation to compile_if; helper extraction had displaced it. The intermediate
lint failure remains in `match-affine-clippy.log`; final strict all-target lint
checks pass in `match-affine-final-clippy.log`.
Final lint log hash: `d877e7967daf74c98097e075ed2e721514f3cbffd32d17f15cebc29d93e96b0f`.

Selected final input hashes (not a complete qualification receipt):

- SSA lib: `6c48bb556bbcd8b1236f3f464575fed81638215c2ddd1e7a24f18cdce239f16f`.
- SSA execution tests: `d6acd6fd55f5c487940744d0a9b40a06414ab7dc62108d99580543ad53af6660`.

## Remaining boundaries

This qualifies outer affine text moving across bool-pattern selection and
non-consuming guards. It does not qualify affine pattern destructuring, nominal
payload shapes, all guard side effects, or source-match support. The nominal SSA
admission defect, final current-input evidence reconciliation and full repository
aggregate are still open. No live native pins, baseline, CI upload or owner
decision was changed. Prior record/text and array measurements remain historical
measurements of their recorded snapshots, not automatic qualification of all later
changes.
