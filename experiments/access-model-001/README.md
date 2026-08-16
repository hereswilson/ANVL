# access-model-001

This critical M1B-007 experiment compares seven private implementations of
Core-0 second-class `read`/`inout` access. The audit, owner variables,
candidates, cases, holdouts, mutations, metrics, selection rule, and validity
limits are frozen before expanded research synthesis or executable results.

Run the complete focused replay with:

```powershell
./experiments/access-model-001/check.ps1
```

`execution-amendment.json` records the post-freeze discovery that fixed-array
index typing and static index identity lacked authority. It preserves every
frozen hash and adds nine separately reported supplemental cases. `model.ps1`
executes all candidate/case rows and mutations; `formal-model.ps1` independently
explores access/reborrow/release transitions; `measure.ps1` records only
script-level Windows and Ubuntu/WSL evidence.

`owner-review-amendment.json` records the later adversarial cost review. It
preserves the frozen comparison while replacing the original Copy-snapshot
recommendation with uniform full-call `read` access. Repository owner
`hereswilson` approved that revised Decision 0025 on 2026-08-15.

The frozen experiment cannot itself change source semantics and its result
continues to stop at the historical owner gate. Accepted Decision 0025 and the
separately recorded M1B-007 production evidence authorize and validate the
private checker; no frozen input or favorable candidate result was rewritten.

The control is a dependency-free call-frame place trie, not Rust's public
reference/lifetime model; production may use a compact vector for the same
logical access set until measurements justify an index. Richer candidates must
win a preregistered Core-0 case to justify their extra state. Runtime-only
enforcement, hidden copying of affine values, and public access graphs fail the
hard constraints.
