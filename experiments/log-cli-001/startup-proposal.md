# ANVL-owned workspace initialization proposal

Date: 2026-10-01. Status: proposed, not approved or implemented.
Consumer: LOG-004 startup; F04 arrays and F30 application I/O. Decisions0046/47/48
remain unchanged. This proposes one source capability, not a new host grant.

## Finding and recommendation

The real application must create its own 65536-byte line buffer, 4096-byte output
buffer, 256-byte service storage and4096 Group rows. Rust-created test arguments
do not demonstrate that startup.

Current grammar core0.ebnf array-expression permits element lists only; the
semicolon in array-type is not an expression. Parser array_expression, checker
check_source_array, constant build_array and source elaboration all agree.
LIFE-001 requires initialized variables. There is no accepted compact initializer
or uninitialized-array escape. Decision0046 reserves new syntax for owner approval.

Recommend Copy-only fixed repetition: for example, 'var input = [0_u8; 65536];'
and 'var groups = [empty_group; 4096];'. This is a small language extension, not a
silently missing implementation of existing syntax.

## Exact proposed contract

- Expression [seed; N] constructs [T; N], with T the checked seed type and N a
  nonnegative integer literal following existing array-type length rules.
  No runtime length, inferred length, const-generic expression or generator.
- Seed is evaluated exactly once, even when N is zero. If it fails, propagate
  the same failure/ordered effects; no array result. Do not duplicate the seed
  expression during desugaring or erase its effects for the zero case.
- T must satisfy existing Copy rules at every length, including zero and one.
  No affine cloning, implicit user clone call or new borrowing/cleanup semantics.
  Contextual element typing/type identity follow existing fixed arrays.
- Elements have ordinary independent Copy value semantics: mutating one element
  cannot change its siblings or the original seed. Internal immutable sharing is
  allowed only when this behavior and existing logical accounting are preserved.
- Constant contexts use existing effect restrictions, checked-failure diagnostics
  and resource enforcement, not a second evaluation semantics.
- Existing admission, initialization, effects, target, allocation and fail-closed
  limits remain. A short source expression is not free work or permission for
  unbounded allocation. No product limits are raised by this proposal.
  Existing operations keep their charges/failure behavior; the new constructor
  accounts for the complete expanded logical value, including nested and zero-byte
  elements. Checked size arithmetic and existing limits must reject disallowed
  sizes before size-proportional allocation. Freeze its per-engine charge schedule
  and failure boundaries in the amendment/tests before implementation promotion.
  Fewer syntax nodes/transitions need not mean undercharging; this does not promise
  identical total counters to an expanded expression list.
- Initial execution qualification is source/reference/SSA on both logical widths
  and Windows/Ubuntu. Unsupported Wasm/native paths must reject explicitly rather
  than acquire an untested support claim. Full log startup remains LOG-005 evidence.

The uniform Copy restriction is intentionally narrower than Rust's special cases.
The always-once zero case is explicit: this is value repetition, not calling a
generator once for each output element.

## Alternatives and source evidence

Primary sources reviewed October1:

- [Rust array expressions](https://doc.rust-lang.org/reference/expressions/array-expr.html):
  ordinary repeat operands evaluate once; constant-item/block operands have
  separate rules, and Copy requirements have exceptions. Reuse the ordinary
  value-repetition idea, not the extra cases. Zero-length evaluation is a
  deliberate observable choice, not an optimization detail.
- [Go composite literals](https://go.dev/ref/spec#Composite_literals): omitted
  array elements receive the element type's zero value. That offers terse zero
  initialization, but adopting a general default-value mechanism would be a
  different ANVL design. Explicit seeds support nonzero sentinels and existing
  record invariants without requiring every type to have a default.
- [Rust array::from_fn](https://doc.rust-lang.org/std/array/fn.from_fn.html):
  index-ordered generation can make distinct non-Copy values and calls nothing
  for an empty array. It is more general, but needs a callable/generator boundary
  and failure/partial-initialization rules. Those are not required by this CLI.

Existing explicit lists need no new syntax and remain a legal alternative.
However, the exact flat65536-element input requires at least131071 element/comma
tokens, before surrounding syntax; the shared source pipeline uses LexLimits65536
(pipeline.rs). Thus that direct fallback exceeds the current lexer allowance by
construction. This is a source/code-bound deduction, not an executed startup
benchmark. Increasing lexer/checker/graph allowances for generated lists is a
separate measurable alternative, with larger artifacts and no source ergonomics.
No ANVL repeat-vs-list performance comparison has yet run.

Host zero-initialization is easy in Rust but would move source-owned startup into
an unapproved host facility. Uninitialized storage would weaken LIFE-001. Neither
is an approved workaround. Retain the simplest explicit-seed design unless the
implementation experiment exposes a material semantic or resource problem.

## Approval scope and implementation gate

Approval must cover a governed syntax/semantic amendment and narrowly required
paths: grammar/rules/obligations/semantic assets and generators; syntax/type/const
checking; semantic/elaboration/runtime/SSA construction and verification; relevant
conformance/independent expectations; LOG task/evidence scope and documentation.
Any required public graph schema/identity change must be recorded and regenerated
through the existing authority process, with prior revisions preserved. Do not
hand-edit generated output or simply refresh historical evidence.

TDD after approval: zero/one/many; contextual and wrong types; invalid/oversized
lengths; affine rejection even at zero/one; effectful seed runs once for N0/N1/N3;
seed panic/order; nested Copy record independence after mutation; constant checks;
real source-owned256/4096/65536 startup; both engine/width/host paths and exact
resource boundaries. Literal and independent expectations plus faults for repeated
seed evaluation, skipped zero seed and shared mutable siblings must discriminate.
Compare compact construction with a manageable explicit-list baseline before
claiming compiler/artifact/runtime/memory benefits. Include nested seeds and
zero-byte/unit elements so small physical storage cannot evade element limits.
For each exposed unsupported backend, test explicit rejection without a published
executable artifact or host effects. An absent native route remains unsupported,
not a successful rejection test. Compact representation must not evade expanded
logical-value accounting or admission.

Research and inspection make this approval-ready, not implemented or qualified.
Root owns integration; no changes to language authority are made while approval
is pending. Existing line-composition qualification can finish independently.
