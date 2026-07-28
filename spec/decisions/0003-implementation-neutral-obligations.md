# Decision 0003: separate obligations from implementation coverage

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: AUTH-001, TST-001, TST-003

Normative conformance obligations describe what every implementation must
demonstrate. Their previous `status` and `tests` fields incorrectly mixed the
language specification with the state of one implementation and provided no
safe input path for M1 to update coverage.

The obligation registry is therefore implementation-neutral. Per-
implementation manifests claim obligation IDs and link them to stable case IDs
from an authority-pinned case index. Absence from a manifest means the
implementation makes no claim. A claim is valid only when every linked case
exists, names the obligation's rule, and passes in the implementation's current
evidence run.

The specification graph continues to cover registration, orphan, duplicate,
and stale-obligation checks. Passing results remain execution evidence rather
than mutable specification state. This supports Stage-0 Rust, the independent
semantic model, and future implementations without conflating their coverage.
