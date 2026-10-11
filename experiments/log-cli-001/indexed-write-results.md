# Indexed-write implementation checkpoint

Owner approval is recorded in `indexed-write-approval.json`; the original proposal
is retained unchanged and is historical, not a current pending-approval status.

Implemented: checked single-index assignment roots, RHS-first evaluation, index
evaluation once, current-array update after index side effects, Bounds panic with
existing provenance, SSA checked success/failure paths and inout commit/copyback.
SSA admits only the supported structural Copy-array element types and independently
checks operand/result types, ownership and literal bounds proofs. No source syntax,
diagnostic code, host grant or stable target ABI was added.

The additive Rust enum/API extension was explicitly authorized. Existing in-memory
graph/SSA envelope versions remain unchanged: no serialized reader/opcode table
was extended or existing operation reinterpreted. Rust consumers must rebuild and
handle the new variants; unsupported Wasm operations still fail closed. This is
not a backward-compatible binary ABI or persisted-artifact format promise.

Tests cover writes and RHS ordering on both pointer widths, loops, success and
panic inout outputs, RHS arithmetic failure, bounds failure without overwriting,
index-call mutation of the destination array, nested calls and safe pure writes.
The forged-index verifier control now covers reads and writes. No ignored write
test remains. A test exposed bounds effects incorrectly attributed to the index
call instead of the destination place; the original failing receipt is retained.

## Remaining qualification

- Requested adversarial cases and release measurement matrix are now complete;
  see [qualification results](index-qualification.md). They expose substantial SSA
  allocation traffic and justify an internal storage/copy optimization experiment.
- The SSA interpreter currently clones owned array values when obtaining operands;
  explicit one-operation representation does not imply constant runtime or memory.
  The reference interpreter updates its current local array slot directly. Neither
  is a production streaming performance qualification.
- Records/text, application-sized witnesses and full integration remain pending.

The implementation follows accepted ANVL ARR-001/EXP-002 and Decisions 0025/0026.
The research refinement from the approval discussion remains applicable:
[LLVM insertion operations](https://llvm.org/docs/LangRef.html#insertelement-instruction)
support explicit-update precedent but not ANVL bounds-panic semantics; aggregate
`insertvalue` requires constant indices. Internal checked address/store is distinct
from exposing general source-level references. No winning performance claim is made.
