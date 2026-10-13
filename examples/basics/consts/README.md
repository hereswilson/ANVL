# Constant probes

Probes for top-level `const` declarations, written October 12, 2026 against
68d794a (`feat/enums`), before constants run. Same format as
`examples/basics`: `expected.json` holds each answer, and `run.py` runs them.

```
python examples/basics/run.py target/release/anvl --dir <this folder>
python examples/basics/run.py target/release/anvl --dir <this folder>/twins
```

Spec: guide section 6.4 (CST-001 to CST-004, the limits paragraph, prelude
MIN/MAX), `spec/const-eval.json`, Decision 0021 (constant engine), Decision
0048 / INT-003 (shifts), INT-001/002, FLT-001/003, `spec/operators.json`
(const eligibility, short-circuit evaluation), MAT-002 and NAM-005 (patterns),
and diagnostics K6101-K6104.

## What is here (52 probes)

| Probe | Kind | Covers | Today |
| --- | --- | --- | --- |
| 01 | value | one u64 constant | CLI0001 module shape |
| 02 | value | forward references only (CST-003) | CLI0001 |
| 03 | value | the constants of 02 in another order, mixed with `main`, one declared after its user | CLI0001 |
| 04 | value | u64 `+ * / % & \| ^ ~ << >>` at full width | CLI0001 |
| 05 | value | signed: truncating `/`, remainder sign, unary `-`, `i32::MIN + 1` | CLI0001 |
| 06 | value | shifts: mixed count types, bit loss, arithmetic and logical `>>` | CLI0001 |
| 07 | value | char ordering, `!`, `&&`, `\|\|`, `==`/`!=` on tuples, records, arrays, variants | **bug**: T3001 at 11:28, then K6101 |
| 08 | value | short-circuit: skipped `70000 / 0` and `255_u8 + 1` are not evaluated | CLI0001 |
| 09-12 | value | tuple, array (with repeat, usize index constant), record, enum constants; constant as match scrutinee | CLI0001 |
| 13 | value | `Option` / `Result` constants | **bug**: K6101 at 3:1 |
| 14 | value | f64/f32: 0.1+0.2, 1/0 = inf, NaN, -0.0, binary32 overflow | CLI0001 |
| 15 | panic | `TOP + 1_u8` in a body is a runtime Overflow, not K6103 | CLI0001 |
| 16 | value | `u64::MAX`, `i8::MIN` in initializers | CLI0001 |
| 17 | value | `u64::MAX` in a function body | **bug**: N2001 at 4:16 |
| 18 | value | constants in loop bounds, arguments, match scrutinee, several functions | CLI0001 |
| 19 | value | `pub const` with an unsuffixed literal | CLI0001 |
| 20 | value | 400x400 repeat constant (under the value-node limit) | CLI0001 |
| 30-36 | reject | K6103: u32 overflow in an unused constant, `/ 0`, `MIN / -1`, `-MIN`, shift by width, negative count, failure inside an array element | pass |
| 37-39 | reject | K6102: self cycle, three-cycle, cycle through a short-circuited operand | pass (code only) |
| 40-49 | reject | K6101: call, if, match, loop, block with statements, indexing, field access, take, `?`, panic | pass |
| 50 | reject, provisional | K6101 or A7001: typed hole | **bug**: no diagnostic |
| 51, 52, 54, 55 | reject | K6101 (CST-001): text, Box, record holding text, `Maybe<Box<u8>>` with no Box in the value | pass |
| 56 | reject | missing type annotation: P1102 | pass |
| 57 | reject, provisional | `const N: _` | internal error |
| 58 | reject | `const WIDE: u64 = SMALL` (u32): T3003 | pass |
| 59 | reject | a constant's name in a pattern is a new binding: N2002 | pass |
| 60 | reject | constant as an array length: P1102 | pass |
| 61 | reject | 1,001,001 value nodes: K6104 | pass |
| 62 | reject | assignment to a constant: O4007 | pass |

Values fill their types (2^32 + 5 for u64, 70000 for u32, 65535 for u16), and
the multi-type probes (06, 07, 08, 14) return one bit per check, so any wrong
part changes the answer.

Every rejection was checked twice: the code and location are today's output
pointing at the intended token, and the same program without the mistake is
accepted (stops only at CLI0001). Locations: K6103 and most K6101 point at the
start of the failing expression; K6101 for a call points at its `(`; K6101 for
a non-Copy type points at the declaration (`const`).

## Twins

`twins/` holds each value probe with its constants written as literals or
locals. 19 of 20 run and give the expected answer at 68d794a. Twin 14 is
provisional: float literals do not run yet (CLI0001), though it type-checks.
Twins 16 and 17 write MIN/MAX as literals because of bug 3 below.

## Status at 68d794a

Probes: 31 of 52 settled pass (all rejections); 21 fail; 1 provisional.
Twins: 19 of 19 settled pass; 1 provisional.

Value probes 01-20 all type-check and stop at "module shape is not yet
supported by source execution", except these checker bugs:

1. Prelude `Option`/`Result` constants are rejected (13).
   `const S: Option<u32> = Option::None;` gives K6101 at 3:1
   (non_copy_constant_storage). Option<u32> is Copy (OWN-001) and variant
   construction is allowed (CST-002). The constant engine's Copy table only
   holds source structs and enums.
2. Array literals and variant constructors as operator operands (07).
   `const B: bool = [7_u16, 7_u16] == [7_u16, 7_u16];` gives T3001;
   `const B: bool = E::Two(3_u8) == E::Two(3_u8);` gives K6101 (treated as a
   call). Both work in a function body. The engine only builds these forms
   when an expected type is given.
3. `u64::MAX` in a function body gives N2001 (17). The prelude constants only
   resolve inside constant initializers.
4. A typed hole in a constant prints `Source("source rejected: []")` with no
   code (50). The same happens for a hole in a function body.
5. `const N: _ = 5_u32;` gives the internal error
   `Source("InvalidCanonicalType")` (57).
6. K6102 is reported at 1:1 for every cycle (37-39). The diagnostic is keyed by
   the symbol, not an expression, so no source position is found. Those
   probes record the code only.

## Open questions

- `_` as a constant's type (57): CST-001 requires an explicit type, but no
  code is given. K6101 is a placeholder.
- A block with no statements, `{ 1_u32 }`: CST-002 forbids "blocks with
  statements", but `const-eval.json` lists no block form as allowed, and
  Decision 0021 says only the listed forms are accepted. The checker rejects
  it (K6101). No probe; the wording should be tightened.
- Typed hole (50): M1B-004 says K6101, and A7001 also exists. If both are
  reported, the CLI prints only the first. Which one comes first should be
  stated.
- Constants are not allowed as array lengths or patterns. The grammar takes a
  literal length, and MAT-002 makes a bare identifier a binding. 59 and 60
  record this; a later language version may want constant lengths.
- Imported constants (CST-003) need a module graph, which the single-file
  runner cannot express. They are not covered here.
- The limits on expression depth (256), steps (1,000,000) and dependency edges
  (65,536) are not probed. Nested parentheses hit the parser's depth limit
  first: 100 levels give `Source("Tree(LimitExceeded(OpenNodeDepth))")`.


## 2026-10-12 review changes

- 53 (constant of function type) removed: it duplicated fn_values/40.
- 50 (typed hole) is provisional: K6101 and A7001 both claim typed holes until the owner sets the order.
- 14 checks negative zero with `1.0_f64 / NEG_ZERO < 0.0_f64`, which a positive zero would fail.
