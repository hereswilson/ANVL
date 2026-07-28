# Decision 0005: enforce task-appropriate development methods

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: AGENT-003, AGENT-004, AGENT-006, TST-001

Strict test-driven development is valuable for observable compiler behavior but
manufacturing a failing test for documentation, generated assets, or authority
bookkeeping creates ceremony without additional confidence.

Every task added after repository revision
`0a786b77b915a7bcc453e34c6df942e8717a0e48` must therefore declare whether it
changes observable implementation behavior and select one method:

- `tdd` for behavior changes, with the same focused command recorded failing
  for the intended reason and then passing; or
- `validation_first` for non-behavioral work, with no artificial red run and a
  deterministic passing validation.

Task and evidence schemas carry the classification and cycle. CI rejects a
missing or mismatched method, a passing red run, different red/green commands,
equal red/green output hashes, a failing green run, or a fabricated red run for
validation-first work. Tasks present at the boundary revision remain valid
historical evidence and are explicitly grandfathered by the checker.
