# LR14 shift-count comparison — 2026-09-26

Recommendation for owner consideration: **directly checked integer counts**,
retaining `usize` contextual typing for unsuffixed count literals. This avoids a
required conversion for already-typed counters without inserting any implicit
numeric conversion. It also gives the signed-count wording in INT-003 a direct
meaning: negative and oversized typed integer counts fail with `InvalidShift`.
This is a proposed policy, not a selection or an approved authority change.

The strongest objection is implementation and compatibility cost: exact `usize`
is already established by the operator registry, checker and constant-engine
evidence. Broadening the row alone cannot qualify all consumers. If the owner
prioritizes the narrowest compatibility repair, exact `usize` remains defensible;
the corpus does not establish that conversion avoidance outweighs that cost.

## What ran

[shift-policy.py](shift-policy.py) is a 153-line, standard-library-only Python
policy model. Its 35 hand-derived cases were written and hashed before candidate
implementations were added. The frozen oracle hash is
`0edf7562399380740314eee5fd2d1e82b72f6c2230d760cdd311e3745cb36f3b`.
The expectations remained unchanged through the implementation and fault checks.
[Retained results](shift-policy-results.json) bind the model, operator registry,
rules and earlier operator/constant holdouts by SHA-256.

Command: `python -B experiments/process-018/shift-policy.py --check`.
The local run used the bundled Python executable because `python` is not on PATH.
Result: **210 exact outcomes passed; 10 injected faults rejected; retained result
matched exactly**. These are fresh model results, not production red/green TDD,
compiler execution, independent external review or native W32/W64 execution.

The corpus holds input counter types fixed and includes signed/unsigned variables,
contextual literals, 0, width-1, width, negative and very large counts, logical
W32/W64, fixed-width and target-width left operands, arithmetic/logical right
shift, noninteger controls, and three loop-style 0..7 count sequences. Seven
additional adaptation cases expose conversion/construction failure separately.
Safe left values avoid adding an overflow or left-shift bit-loss policy question.

## Compared contracts

| Candidate | Already-typed RHS | Unsuffixed literal context | Out-of-range behavior |
| --- | --- | --- | --- |
| Exact `usize` | Only `usize`; others require an explicit checked conversion | `usize` | Representable count >= left width: operator `InvalidShift`. Negative/wider source values can fail the explicit conversion first. |
| Directly checked integers | Any current primitive integer type; preserve its type/value | `usize`, deliberately unchanged | Check mathematical value against `0 <= count < left width` before any backend narrowing; otherwise operator `InvalidShift`. |
| Width-bounded unsigned | Hypothetical `Count<left-width>`; ordinary integers require explicit checked construction | `Count<left-width>` | Literal rejection or construction failure before the shift. An admitted bounded value cannot cause count-range `InvalidShift`. |

`Count<N>` denotes exactly 0..N-1. It is a proposal-only stand-in, not current ANVL
syntax, a new selected primitive, or a proposed ABI. ANVL does not currently have
the u3/u5/u6/u7 types that could encode counts for its primitive widths. The model
specifies a construction *failure phase*, not its future API, error type or panic
effect. Consequently bounded counts preserve the permitted mathematical range
but intentionally change where failure happens; they are not equivalent runtime
semantics. No candidate silently converts an already-typed operand.

The integer candidate's unchanged literal context is an explicit scoping choice:
`-1` as a contextual count is rejected as an unrepresentable `usize`, while an
already-typed `i32` value -1 reaches `InvalidShift`. Choosing a signed/default or
width-derived literal context is a separate policy question, not a hidden benefit
in this comparison. Typed variable versus explicitly suffixed literal syntax is
not parsed here; both are represented by their already-established type/value.

## Observations, not a popularity score

The 28 direct-input cases run at both targets (56 target/case pairs per policy):

| Candidate | Value outcomes | `InvalidShift` | Literal range rejection | Noninteger rejection | Sites needing explicit adaptation |
| --- | ---: | ---: | ---: | ---: | ---: |
| Exact `usize` | 22 | 9 | 3 | 4 | 18 |
| Checked integers | 32 | 17 | 3 | 4 | 0 |
| Bounded unsigned | 16 | 0 | 10 | 4 | 26 |

Each type-rejected input counts as one adaptation site per target. A loop site
does not count as eight source conversions; its checked conversion/construction
may execute per iteration. The corpus intentionally exercises incompatible
counter types, is not representative of program frequency, and cannot establish
human/AI readability, diagnostic helpfulness or defect rates. More accepted
programs is a policy difference, not an automatic quality score.

Concrete distinctions:

- `u8 << i32(7)` requires a `usize` conversion under the baseline, is directly
  valid under integer counts, and requires bounded construction under `Count<8>`.
- `i32(-1)` fails baseline conversion, causes integer-policy `InvalidShift`, and
  fails bounded construction. The oracle rejects mixing up these reasons.
- Typed `u64(4294967296)` gets integer-policy `InvalidShift` at both targets;
  truncating it to W32 before checking incorrectly turns it into zero. Explicit
  conversion to baseline `usize` fails on W32 but succeeds then reaches
  `InvalidShift` on W64. `u128(18446744073709551616)` exceeds both `usize` widths.
- Contextual `4294967296` is unrepresentable on W32 but reaches `InvalidShift` on
  W64 under the first two policies. `usize(1) << 32` depends on the left width:
  invalid on W32, 4294967296 on W64. Fixed `u64 << 63` is valid on either target.
- Ordinary `usize`, `i32` and `u8` loop counters expose adaptation needs. A loop
  designed around an existing bounded count could amortize construction, but its
  increment, width-valued termination sentinel and cross-width reuse need design.
  Those alternatives are not modeled and could improve the bounded candidate.

Ten fault controls test implicit acceptance by each restrictive policy, wrongly
rejecting signed integer counts, deferring bounded rejection to runtime,
pre-check W32 truncation, absolute-valuing negative counts, using target width
instead of left width, allowing count == width, wrong failure phase, and logical
instead of arithmetic signed right shift. All fail the unchanged literal oracle.
This reduces self-confirming coverage risk; one author still wrote both oracle
and model, and the faults are controlled model mutations, not production bugs.

## Implementation implications and approval boundary

Existing [operator holdouts](../operator-typing-001/holdouts.json) P06 and
[constant holdouts](../constant-engine-001/holdouts.json) H06 require exact
`usize`. Their retained successes establish a baseline contract, not a comparison
winner. TYP-002 prohibits implicit numeric conversion, but does not by itself
forbid an operator from admitting several exact integer RHS types.

Qualitative engineering implications, not measured compiler cost:

- `usize`: preserve dispatch/metadata and literal context; repair INT-003 wording
  and requalify the governed consumers. Explicit conversions retain a distinct
  failure path; callers can deliberately map that failure if desired.
- Integer: revise RHS admission without a guessed common type; retain left result
  type; check signed negativity and mathematical magnitude before safe backend
  count narrowing. Constant evaluation, admitted execution, lowering and backends
  require qualification for every signedness/width combination. Literal context
  must remain explicit even though a broad family row provides no exact RHS type.
- Bounded: design a type/constraint, construction and error contract, generic and
  loop behavior, representation and all consumers. Range checking may move out of
  individual shifts if values are reused. No runtime speedup is measured or claimed.

Inspection also found why no model-to-runtime claim is justified: current
`anvl-type/src/const_eval.rs::numeric_binary` has a separate unsigned count path,
while `anvl-runtime/src/lib.rs::apply_binary` dispatches on same-width,
same-signedness operand pairs before numeric helpers. This observation does not
prove an admitted-source bug or prescribe a repair; the lowering/admission path
needs tracing. It is an additional reason not to treat a registry edit as complete.

Owner approval must select the count-type policy and literal context before a
production rule change. A checked-integer selection should explicitly authorize
the exact integer RHS family, no implicit conversion, unchanged left result type,
negative/oversized `InvalidShift`, and check-before-narrowing behavior. Then draft
the narrow governed authority patch and requalify affected consumers. Neither this
model nor earlier endorsement of pressure-testing grants that approval, closes
PROCESS-018, repairs the separate native P03 blocker, or authorizes commit/push.
