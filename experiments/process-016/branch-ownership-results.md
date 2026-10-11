# Branch and loop ownership qualification

2026-09-06; PROCESS-016, existing accepted behavior, not a new language decision.

Four source tests were added to the existing records/text suite. The first attempt
also exposed fixture mistakes (missing while-expression semicolons and forbidden
active-path shadowing). Those errors are preserved in
`target/process-016/records-qualification-initial.log`; they are not compiler defects.
The no-shadowing rule and N2002 diagnostic were checked against local authority.

After correcting fixtures, three valid programs still failed. The retained red
`records-qualification-red.log` has SHA-256
`33ab72ae7d843049042ec9b2c332a0a2c05108e681a9509b0bf7864018d17d9d`.
Both red and green use `cargo test --locked --offline -p anvl-elaborate --test source_records_text`.

## Changes

- Checked `if` without `else` now lowers the implicit unit alternative, using the
  same bounded typed-node emission as other unit expressions. Else-if chains are
  still outside this bounded source path.
- Conditional edges explicitly transfer live affine bindings into branch block
  parameters. Previously they were referenced through dominance without the
  ownership transfer required by the unchanged verifier.
- Conditional and match result joins derive ownership from incoming definitions
  and reject inconsistent types/ownership instead of always assigning Copy.
  The branch witness exercises affine text results. Match and value-loop affine
  interactions need further targeted coverage; this is not universal qualification.

The first implementation attempt fixed the join and implicit else but still failed
ownership verification. That failure is retained in
`records-qualification-green-attempt.log`. Adding explicit branch transfers made
all 14 source tests pass; the passing log `records-qualification-green-attempt-2.log`
has SHA-256 `2c64865e2404f377f2cb50efbaf1744e289cfe3b02a113f36ceebc6d959e242f`.

The new positives compare complete reference/SSA observations and hand-calculated
results on W32/W64. The negatives reject conditional reuse and repeated loop moves
with ownership diagnostics. Record/text loop-local reconstruction returns 9; an
inner distinct-name text local does not consume the outer value.

## Broader validation

`cargo test --locked --offline -p anvl-ssa -p anvl-type -p anvl-elaborate` passes
227 tests on each platform after formatting the edited files:

- Windows: `target/process-016/branch-regressions-windows.log`, SHA-256
  `2f7edc1b3248a6f00ff5da8a08b45c5697b1003df72dc8208da11cf6549af273`.
- Ubuntu: `target/process-016/branch-regressions-ubuntu.log`, SHA-256
  `8d42f2271424db44516268edb33942f22b996956acaa1ce40542b79a25c45801`.

Strict clippy passes for anvl-ssa and anvl-elaborate with all targets and warnings
denied (`target/process-016/branch-clippy.log`).

Current SHA-256 inputs: SSA lib
`6e6385d5dfb788a6c0bf40cdf891588f26748c670c4db1e8bfecb3f1ea48bd25`;
elaboration lib `20af7a30adc3df271c53e922d16a6e8ae56e4c77dbe617a06d4755b9b44754e7`;
records/text tests `bcb4da849c8b15c5a1f9df909d036d335a3e71aafc90ddf22f56a03cdf04c9ba`.

This supersedes the earlier current-input SSA snapshot for this work only. Final
binding reconciliation, nominal boundary qualification, record/text performance
measurements and full aggregate remain open. No historical campaign, native-layout
pin, owner decision, CI upload or performance baseline was changed by this fix.
