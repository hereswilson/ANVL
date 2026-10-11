# Decision 0049: Compact Copy-array repetition

- Status: accepted
- Date: 2026-10-01
- Owner: hereswilson
- Scope: LOG-004 startup; Core-0 source semantics 0.3.4

This records the existing approval, not a new owner choice. The owner said
"Okay I give authorization for both"; the exact proposal and scope are frozen in
`experiments/log-cli-001/owner-approval-startup-and-bindings.json`. The proposal
SHA-256 is `6d770a77f0fbade2a727623e94dd6140be3ff651dc2c708efbf28167b003a75a`.

## Contract and rationale

`[seed; N]` constructs `[T; N]`. N is an integer literal using the existing array
type's literal normalization, nonnegative and representable in the selected
target's usize. Runtime lengths, generators, inferred lengths and const generics
are not added. The seed uses existing contextual typing and must have Copy type
at every length, including zero and one. Evaluate it exactly once, even at zero,
with ordinary ordered effects and failure propagation. No result exists if it
fails. Every element is an independent ordinary Copy value: mutations cannot
affect a sibling or the original. No cloning method, affine exception or host
initializer shortcut is introduced.

The frozen proposal compares Rust's ordinary repeat form and special constant
operands, Go composite zero initialization, and Rust's per-element `from_fn`.
ANVL selects a single, explicit seed rule, trading convenience for affine values
and generators for predictable effects, small source/graph size and no new
ownership mechanism. These sources motivate alternatives; they do not establish
performance superiority. The proposal retains its original research and links.

## Construction and failure schedule

Keep existing operations and default limits unchanged. One compact operation
stores a seed edge and length; do not expand N source expressions, graph nodes
or SSA operands. Source inspection uses `array_repeat` with its checked array
type carrying N. Executable `array_repeat` has named roles `seed` and `length`.
The executable graph schema advances to `anvl-tsg-exec/0.3` when that operation
is enabled; this is internal versioned transport, not a stable ABI. Preserve
historical schemas/evidence rather than relabeling them as current passes.

After seed success, use checked arithmetic for the fully expanded result shape.
At N0 it is bytes=0, elements=1, depth=1. Otherwise it is bytes=N*seed.bytes,
elements=1+N*seed.elements, depth=seed.depth+1. Nested and zero-byte/unit values
count fully. Reject overflow and configured limits before proportional allocation.
An impossible host vector layout is size overflow, not an allocator request.

Reference: retain normal entry/seed/continuation transition charges. Then reject
shape/conversion overflow as ValueSizeOverflow. Reuse the existing charge order:
depth, cumulative element overflow, element limit, cumulative byte overflow,
byte limit. Commit result counters only when all checks pass, once, before
reservation. A caught reservation failure yields existing ResourceAbort::OutOfMemory
and retains committed charges; do not call the ordinary result-charging helper
again. Seed effects and charges remain consumed at N0 or on failure.

SSA: lower the seed once. Before cloning/unpacking it, check the prospective
result using its stored shape and all current/suspended live bindings, including
the seed, plus one new binding. Preserve current instruction-entry checks, then
prospective locals, checked shape/sum overflow, depth, elements and bytes. A
failed repeat consumes that instruction transition but inserts no result.
Logical charges do not shrink under Rc sharing. Existing post-insertion live
checks remain live checks, not cumulative charges. Use CounterOverflow for
checked size failure and existing completed ResourceAbort::OutOfMemory for a
caught reservation failure, preserving inout/transcript finalization.

Constants: retain ordinary build/evaluation steps and seed charges, including
seed failure at N0. Charge the whole expanded result's materialized nodes once,
before reservation, even if immutable Arc storage is shared. Count a nonempty
seed's logical tree with a bounded iterative walk, one existing operation step
per visited value; N0 needs no shape walk. Checked conversion/product/sum or
host-layout failure exhausts the materialized-value-node resource (K6104), with
a saturated attempted count when unrepresentable. A failed reservation also
fails closed as K6104; it is not a language constant or fabricated panic.
Existing constant eligibility and failure diagnostics remain unchanged.

Top-level checked reservation does not contain every Rust allocation: nested
Clone, Box, Rc/Arc and boxing allocations retain Decision0028's documented host
OOM limitation. Do not claim total OOM containment or equate logical budgets
with measured physical memory. No default-limit increase is authorized.

## Qualification and staged implementation

TDD covers N0/N1/N3, contextual and invalid types/lengths, affine rejection at
zero/one, once-only effects, seed panic/order, nested independent copies,
constants and literal exact/one-below expanded limits. Retain deliberate faults
for skipped/repeated seeds, aliasing and accounting. Use both engines, logical
W32/W64 and Windows/local Ubuntu. Test source-owned 256/4096/65536 buffers and
Group4096; compare manageable explicit lists before performance claims.

Until executable lowering is implemented and qualified, accepted frontend
repetition must fail explicitly at executable elaboration, never become a
one-element list. Existing exposed Wasm emit/build/component/observe routes
must reject accepted repeat source with an otherwise supported signature.
An absent native route is not a tested rejection. Full CLI startup/profile and
LOG-005 remain open; approval or frontend checks alone do not qualify them.
