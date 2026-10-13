# Match guard probes

Probes for match guards (`pattern if expression => ...`), written October 12,
2026 against 68d794a (`feat/enums`), before guarded matches run. Same format
as `examples/basics`: `expected.json` holds each answer.

```
python examples/basics/run.py target/release/anvl --dir <this folder>
python examples/basics/run.py target/release/anvl --dir <this folder>/twins
```

## Spec sources

- Grammar: `match-arm = pattern, ["if", expression], "=>", expression, ","`.
- EXP-004: arms are tested top to bottom; guards are checked as `bool` but
  ignored for coverage; unreachable arms are T3021.
- MAT-005 / T3020 / T3021 and `spec/pattern-analysis.json`
  (`guards.contributes_coverage = false`, `evaluated_for_coverage = false`).
  Decision 0022: guards are not evaluated or constant-folded for coverage.
- MAT-003 and Decision 0025 item 13: by-read bindings hold a shared access
  through the attempted guard and the selected arm; a false guard releases it.
- OWN-004 and Decision 0024 item 6: in `match take`, failed patterns and
  guards consume no components; only the selected arm receives by-value
  bindings.
- DYN-001: pattern guards are evaluated left to right, exactly once.

## What is here (25 probes)

| # | Kind | Covers | Today |
| --- | --- | --- | --- |
| 01 | value 210000 | true guard selects its arm | CLI0001 |
| 02 | value 4321 | false guards fall through; three guards on one binding pattern | CLI0001 |
| 03 | value 907321 | several guards on the same enum variant, interleaved variants | CLI0001 |
| 04 | value 140129 | guards on tuple-of-Option bindings; guarded row does not cover | CLI0001 |
| 05 | value 71229 | guards on a two-field enum payload, `&&` with a bool field | CLI0001 |
| 06 | value 1224824 | guards on Option and Result payloads | CLI0001 |
| 07 | value 8765 | guards calling pure functions, one with its own guarded match | CLI0001 |
| 08 | value 352345 | `&&`/`||` order and short-circuit inside guards (call log) | CLI0001 |
| 09 | value 313 | guards in arm order, exactly once, skipped when the pattern fails or after selection | CLI0001 |
| 10 | value 1001 | scrutinee evaluated once while guards fail | CLI0001 |
| 11 | value 139997 | guards that would panic are never evaluated when not reached | CLI0001 |
| 12 | panic DivideByZero | panic inside a guard; later arms not tried | CLI0001 |
| 13 | panic Overflow | panic inside a guard of `match take` over `Option<text>` | CLI0001 |
| 14 | value 157024 | guarded arms with `break`, `continue`, assignment in a `loop` | CLI0001 |
| 15 | value 703800 | `match take`: guard reads a text payload; the next arm receives it after a false guard | CLI0001 |
| 16 | value 5167 | `match take` on an enum with text and u32 payloads | CLI0001 |
| 17 | value 210004 | guarded arms never make later arms unreachable | CLI0001 |
| 30 | reject `5:5: T3020` | only arm guarded | pass |
| 31 | reject `7:5: T3020` | two guards covering all u32 still do not cover a variant | pass |
| 32 | reject `5:5: T3020` | `false if true` does not cover `false` | pass |
| 33 | reject `8:9: T3021` | guarded arm after covering unguarded rows | pass |
| 34 | reject `6:14: T3001` | non-bool guard | pass |
| 35 | reject `11:19: O4004` | `inout` of the scrutinee in a guard while `n` is bound | pass |
| 36 | reject `O400`, provisional | `take` of a payload binding inside a guard | **fails: accepted** |
| 50 | value 1070001, provisional | wildcard guard mutating the scrutinee (`_ if bump(inout x)`) | CLI0001 |

Every value and panic probe passes `anvl check` up to "guarded match is not
yet supported by source execution" (CLI0001), which is reported after type,
pattern and ownership checking. Each rejection was checked at the intended
token, and the program without the mistake is accepted.

Values fill their width where it matters (70000 needs 17 bits). Results that
count calls record a decimal log (`log * 10 + id`), so evaluating a guard
twice, out of order, or when its pattern failed changes the answer.

## Twins

`twins/` has a guard-free version of each value and panic probe (01-17):
guards become `if`/`else` inside one arm per pattern. Where a later arm had a
literal pattern (09, 11), the literal test is moved in front of its guard
with `&&`, so a skipped guard is still never evaluated. All 17 twins run and
pass at 68d794a. They use nested `else { if ... }` blocks because `else if`
chains stop with "CLI0001: if shape is not yet supported".

## Checker bug found

- **36: a guard may move a payload binding.**
  `match take o { Option::Some(t) if eat(take t) => 1_usize, Option::Some(t) => text::byte_len(t), Option::None => 7_usize, }`
  (where `eat` has a `take t: text` parameter) is accepted, then stops only at
  CLI0001. OWN-004 says failed guards consume no components. The checker does
  track the move: `Option::Some(t) if eat(take t) => text::byte_len(t)` gives
  O4001. No code is assigned for this case, so the probe accepts any `O400x`.

## Open questions

- **Wildcard guard and scrutinee access (50).** MAT-003 says a non-consuming
  match creates a read access to the scrutinee for each candidate arm,
  active through the guard. Decision 0025 item 14 says a wildcard without a
  binding creates no persistent access. The checker follows the decision and
  accepts `match x { _ if bump(inout x) => ..., _ => ... }`. With a binding
  (35) both agree on O4004.
- **Non-bool guard code (34).** Today's T3001 matches `if`/`while`
  conditions. T3030 ("Condition must have type `bool`") is used today only for
  contracts. If the owner wants T3030 for guards, change 34's value.
- **Code for moving inside a guard (36).** O4005, O4006 or O4001 would all fit.

## Found incidentally (not guard features)

- `assert(a == 2_u32);` with `a = 1` runs on and returns normally (exit 0).
  The guide (line 1367) says false creates `AssertionFailed`. Probes here use
  arithmetic panics instead.
- `panic("boom")` stops with the internal error
  `Source("Verification(Invalid(Signature))")`.

## 2026-10-12 review changes

- 34 (non-bool guard) is provisional: T3030 would fit as well as T3001.
