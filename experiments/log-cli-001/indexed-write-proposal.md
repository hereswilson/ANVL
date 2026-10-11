# LOG-002: bounded indexed-write extension

Status: proposed, not approved or implemented. Date: 2026-09-06.

## Approval requested

Authorize adding the runtime `SemanticOp::IndexWrite` operation and the matching
checked SSA array-update operation, checked-place facts, verifier and interpreter
support needed for one index into a fixed Copy array. Explicitly authorize the
narrow runtime representation/API extension excluded by LOG-002's current
no-public-schema-change constraint; reconcile/version affected contracts rather
than silently reinterpreting an existing operation. No source grammar change,
new host permission, stable ABI promise, commit or push is requested.

The attempted runtime edit was rejected by automatic safety review as beyond
current authority. It was not applied. Preparatory projection-fact edits were
removed; the existing checker bug fix is independent and remains implemented.

## Behavior and limits

- Follow EXP-002: evaluate the RHS once before designating the destination.
- Follow ARR-001: designate the initialized mutable root without copying its
  contents early, evaluate the usize index once, then bounds-check it. Any RHS
  or index-side mutation must be reflected in the current array at commit time.
- Store only after successful RHS and bounds checks; preserve every other element.
  A failure does not roll back earlier RHS/index side effects. It prevents this
  element store, not all prior mutations. Preserve existing inout copyback rules.
- Use existing Bounds panic identity/provenance and explicit SSA failure edges.
  Reconstruct operand/result types and bounds proofs; never trust claimed effects.
- Only a mutable local or inout root, one index, and fixed Copy-array elements.
  Nested/field projections, affine replacement/drop, index inout arguments, and
  general references remain explicitly unsupported in this slice.
- Unsupported backend paths must reject explicitly. Reference/SSA qualification
  does not imply native/Wasm qualification or application performance.

## Comparison and evidence

The accepted local authorities are ARR-001, EXP-002, Decision 0025 V02 and
Decision 0026 V08. Decision 0030 says SSA is compiler-private/disposable; that
does not automatically authorize changing the exported runtime operation set.

The [Rust Reference](https://doc.rust-lang.org/reference/expressions/operator-expr.html#assignment-expressions)
(reviewed 2026-09-06) also evaluates an assignment's RHS before its assignee.
This supports the ordering precedent, not proof of ANVL implementation correctness.

| Approach | Assessment |
| --- | --- |
| Explicit checked update | Recommended: one typed operation, explicit failure and later optimization path; adds runtime/SSA surface and verifier obligations. |
| Rebuild every element through existing reads/conditionals | Avoids an operation but grows generated work/code with array length; poor fit for 4096-byte buffers. Not benchmarked. |
| General mutable references or raw memory | Larger lifetime/aliasing and profile scope than this task needs. |

The real execution red is retained in `target/log-cli-001/index-write-red.log`.
Its source test covers element preservation and RHS mutation of the index variable.
It is explicitly ignored pending approval, not counted as a pass. Before shipping,
extend it with loops, inout copyback on success/panic, RHS/index single evaluation,
RHS failure before designation, bounds failure without store, current-array reads
after index side effects, immutable/type rejection, forged SSA rejection, both
target widths and Windows/Ubuntu execution. No performance comparison is claimed.

Separately, a fail-first checker test found out-of-bounds writes accepted without
declared panic. The shared read/write bounds-effect check now rejects those cases
and admits proven-safe writes under the already accepted rules.
