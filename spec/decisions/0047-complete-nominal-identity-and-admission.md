# Decision 0047: Complete nominal identity and checked admission

- Status: accepted
- Date: 2026-09-07
- Owner: hereswilson
- Scope: PROCESS-016; amendments to Decision 0027 and the SSA admission contract

The owner approved the recommendation with "Ok I approve the recommendation"
after reviewing the exact contract, demonstrated defects and migration/validation
tradeoffs. Adopt `experiments/process-016/nominal-authority-patch-draft.md`, SHA-256
`dd762fabf33da47beac94029bc4406a33af51891629ca0665ed275d747939cca`.
That proposal remains immutable historical input, including its proposed status;
this decision records acceptance, not completed implementation.

The accepted contract requires shape-complete v2 definition/component identities,
direct dependency edges, an immutable checked context tied to exact source and
target, context-bound typed values preserving generic arguments, and deterministic
bounded pre-execution admission with distinct context/type/limit errors. All new
build definitions migrate together; old identities remain historical only.

Source syntax and source edition are unchanged. This does not authorize a new
public nominal export, ABI, serialized context or admission wire format. Numeric
budget defaults require measurements. No zero-cost, safety-certification or
production-readiness claim is approved.

The full test-first migration and qualification requirements of the accepted
proposal remain mandatory. Preserve historical artifacts, requalify current
consumers, and record any newly exposed semantic ambiguity rather than silently
extending this decision.

## Accepted variant payload clarification, 2026-09-07

The owner approved the pending recommendation with "I approve the variant payload
forms". Adopt `experiments/process-016/variant-payload-representation-proposal.md`,
SHA-256 `b67acdfe57fcd362c291c4bc591348c77889dfa900b1bca9940982e8223b9aea`.
Keep that proposal immutable, including its historical proposed status; acceptance
is recorded here and in `experiments/process-016/owner-approval-0047-variant.json`.

The exact checked enum subject and variant ordinal select the payload convention:
unit has no payload; unary tuple has its single value directly; empty/multiple
tuple fields and all record fields use a present RuntimeValue tuple in declaration
order. Record payloads do not introduce another nominal definition. Exact shape,
arity and field types remain mandatory. Charge the enclosing value, any tuple
container and each child under one caller budget at actual traversal depth, before
growth or substitution; do not eagerly clone an entire payload list before fuel.

This clarification preserves existing Option/Result behavior and adopts no new
tags, digest domains, source syntax, public wire API or ABI/layout convention.
Approval authorizes implementation and the proposal's full acceptance tests; it
does not establish that implementation, qualification or Decision 0047 is complete.

## Accepted typed-output clarification, 2026-09-09

The owner approved the recommendation with "Ok I approve of that". Adopt
`experiments/process-016/typed-output-boundary-proposal.md`, SHA-256
`a8e6bef84af1b563e1e9a5f127befa72f84f5846fe361adee45794be674965f0`,
with all six clarifications in
`experiments/process-016/typed-output-boundary-review.md`, SHA-256
`ab1e9f296b44bafdbfcd6db83e05a657cdbc6ed53c6ab5667a12cc83aeb75b82`.
Both documents remain immutable historical approval inputs; this amendment and
`experiments/process-016/owner-approval-0047-output.json` record acceptance.

Use a distinct post-execution envelope, whole-observation borrowed validation
under one explicit output budget, and ownership transfer only after fallible
preparation. Preserve original observations on recoverable output failure and
typed envelopes on recoverable raw-reconstruction failure. Recorded events do
not authenticate external effects, and output validation never rolls back or
automatically repeats execution. Complete and stopped observations follow the
review's explicit coherence matrix; stopped outputs remain untyped. Execution
origin and structural admissibility remain separate claims.

This authorizes production TDD and the full acceptance campaign, not completion.
No new language outcome, source syntax, wire format, ABI or numeric default is
adopted. Prototype results are not runtime qualification or crash/OOM recovery
guarantees. Existing pre-execution admission guarantees remain unchanged.
