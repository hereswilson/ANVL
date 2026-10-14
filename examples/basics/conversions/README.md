# Numeric conversion probes

Probes for ANVL's numeric conversion API, **approved by the owner on
2026-10-14**. They were first written on 2026-10-12 against a proposal; this
revision follows the approved API and was checked against commit d1c462c.
The compiler does not implement the API yet, so the value, panic and E5001
probes fail today at the first conversion (N2001, a name that does not
resolve). That is the expected state. Only probes whose expected value still
depends on an undecided diagnostic code are `provisional: true` (49-52, 55);
their notes say why. The probes compare values and never print floats or
aggregates, so they do not depend on the provisional display format.

```
python examples/basics/run.py target/release/anvl --dir <this folder>
python3 <this folder>/check/check.py [path-to-anvl] [--values]
```

## What changed on 2026-10-14

- **No `T(f)` from a float (item 3).** 17-21 now use `T::trunc_from(f)`, with
  the same cases and values. 44 uses `i64::trunc_from(x)` (still E5001).
  48 uses `i32::trunc_from(NAN)` in a constant (still K6103). 29 gains a
  constant `i32::round_from(-2.5)` = -3 (mask 127 -> 255).
- **`checked_from` from a float is exact (item 5).** In 22, 255.9 and -0.9 now
  give None. Seven cases were added: -0.0 -> Some(0), 2.5 -> None,
  255.0 -> Some(255), -2^63 -> Some(i64::MIN), 2^63 -> None (i64),
  the largest f64 below 2^64 -> Some (u64), and 2^52 - 0.5 -> None (mask
  511 -> 65535). In 34, 2.9 now gives None. Three cases were added: -0.0,
  2.5 and -2^31 (mask 255 -> 2047).
- **Effects follow C4 / Decision 0026 V08 (item 8).** Old 43
  (`43_reject_literal_narrowing_in_pure_fn`, E5001) is now
  `43_constant_narrowing_in_pure_fn`. It is a value probe (250):
  `u8(5_u32)` and `u8(LIMIT)` are accepted in `!{}` functions. 42's open
  question is settled: the pair is judged on both widths, so it is E5001.
- **New probes:**
  - 35 `float_rounding_modes` (23-bit mask)
  - 36 `round_overflow_panics`
  - 37 `floor_negative_to_unsigned_panics`
  - 38 `constant_overflow_runtime_panic`
  - 55 `reject_float_constructor` (provisional, T3001 suggested)
  - 56 `reject_round_from_in_pure_fn`
  - 57 `reject_constant_overflow_in_pure_fn`
  - 58 `reject_local_narrowing_in_pure_fn`: locals are not constants (C4).
    This one is an addition beyond the requested list.
- **Codes reconsidered.** 52 changed from N2001 to T3001, the code the decision
  suggests for item 3, because `i32::wrapping_from` now exists for integer
  sources. It stays provisional. 49, 50, 51 keep their values and stay
  provisional (see their notes). 53 (P1102) and 54 (T3003) are settled.
- **Provisional flags.** 01-48, 53, 54, 56-58 are now `provisional: false`.
- **Notes.** The notes now say "Approved 2026-10-14" and cite the item.
- **check.py** implements the approved API (see Cross-check).

## The API these probes pin down (approved 2026-10-14)

Item numbers follow the decision. The effect rule is the decision's C4. The
mapping of the other C1-C6 labels to items was not available, so notes cite
items.

1. `T(x)`, T any integer type, x an integer or char: the exact value, or panic
   `Overflow` (INT-001's "narrowing constructor").
2. `T::checked_from(x) -> Option<T>`, `T::wrapping_from(x)` (low bits, two's
   complement) and `T::saturating_from(x)` (clamp), from integers.
3. `T(f)` with f an `f32`/`f64` and T an integer type is a **compile error**.
   Its message offers the named forms. No code is assigned; T3001 at the
   argument is the suggested code (probe 55).
4. `T::trunc_from(f)` (toward zero), `T::round_from(f)` (nearest, ties
   **away** from zero), `T::floor_from(f)` and `T::ceil_from(f)`: float
   source, integer target. Each rounds, then panics `Overflow` on NaN,
   ±infinity or a rounded value outside T. They carry `panic`.
5. `T::checked_from(f)` is **exact**: Some(n) only if f is finite, has no
   fractional part (so -0.0 gives Some(0)) and n fits T; otherwise None.
6. `T::saturating_from(f)`: truncate, clamp, NaN -> 0 (Rust `as`). It is the
   one unnamed rounding.
7. Not offered:
   - `wrapping_from` from floats
   - `as`
   - bool conversions
   - a panicking `char(n)`

   Offered:
   - `char::checked_from(n)`
   - `u32(c)` (`u8(c)` panics above 255)
   - int -> float: rounds to nearest, ties to even, never fails
     (`f32(u128::MAX)` is +inf)
   - f64 -> f32: rounds and overflows to infinity
   - f32 -> f64: exact
8. **C4** (Decision 0026 V08). A conversion contributes `panic` when its
   source/target pair can fail on a 32-bit **or** a 64-bit target. So u64 ->
   usize needs `panic` on the 64-bit CLI. The exception is when every operand
   is a compile-time constant (literals, named constants, const-safe
   expressions of them; locals are not) and exact constant evaluation proves
   that it cannot fail.
   - A failing constant conversion in a body is not a compile error. It
     contributes `panic` and panics `Overflow` at run time, like `TOP + 1_u8`
     in consts/15.
   - In a `const` initializer it is K6103.
   - `checked_from`, `wrapping_from` and `saturating_from` never carry
     `panic`.
9. Conversions are allowed in `const` initializers (CST-002 amended).

There is no implicit conversion (TYP-002: T3003 or T3002, probes 60-68).

**Target.** The CLI compiles for a 64-bit target (`TargetPointerWidth::W64` in
`crates/anvl-elaborate/src/bin/anvl.rs`). The usize probes (09, 11, 12, 15,
16, 33) use W64 values. On W32 several of their literals would be T3002.

## Probes (66)

"Today" is the first diagnostic at d1c462c. Mask probes return one bit per
check, so a wrong case changes the answer. The note in expected.json lists
every case and its expected value.

| # | Kind | Covers | Today |
| --- | --- | --- | --- |
| 01 | value 255 | unsigned widening, also into wider signed types (u8->i16 = 255, not -1) | N2001 |
| 02 | value 127 | signed widening sign-extends the minimums | N2001 |
| 03 | value 1023 | narrowing at both edges of each range, unsigned and signed | N2001 |
| 04 | value 511 | signed <-> unsigned in range | N2001 |
| 05-08 | panic Overflow | u8(256_u16), i8(-129_i16), u32(-1_i32), i32(2^31 as u32) | N2001 |
| 09 | value 511 | usize <-> u32/u64/i64/u8/u16/i128 on W64 | N2001 |
| 10 | value 4295177322 | `xs[usize(i)]` with a u32 counter, `u64(k + 1)` weight | N2001 |
| 11 | panic Overflow | u32(2^32 as usize) | N2001 |
| 12 | value 8191 | u128/i128 extremes under all four integer forms | N2001 |
| 13 | panic Overflow | i128(2^127 as u128) | N2001 |
| 14 | value 4095 | checked_from at the boundaries | N2001 |
| 15 | value 8191 | wrapping_from: 300->44, 200_u8->-56, 98304->-32768, ... | N2001 |
| 16 | value 4095 | saturating_from: -1->0 (u32), 300->255, -70000->-32768, ... | N2001 |
| 17 | value 1023 | trunc_from: 2.9, -2.9, -0.9->0 (u32), ±2^31 edges, 1e38 to i128 exactly | N2001 |
| 18-21 | panic Overflow | trunc_from of NaN (i32), +inf (i64), 2147483648.0 (i32), -1.0 (u8) | N2001 |
| 22 | value 65535 | exact checked_from: None for NaN, ±inf, fractions (255.9, -0.9, 2.5, 2^52-0.5), out of range; Some(0) for -0.0; i64/u64 edges | N2001 |
| 23 | value 2047 | float saturating_from: NaN->0, ±inf->MIN/MAX, clamps | N2001 |
| 24 | value 4095 | int->float ties-to-even: 2^53+1 -> 2^53, 2^53+3 -> 2^53+4, 16777217 -> 16777216, u128::MAX -> f32 inf | N2001 |
| 25 | value 1023 | f64<->f32: exact widening, f32 overflow threshold (2^128-2^103 -> inf), subnormal kept, NaN | N2001 |
| 26 | value 511 | u32(c), u8(c) | N2001 |
| 27 | panic Overflow | u8('\u{100}') | N2001 |
| 28 | value 511 | char::checked_from: 0xD800, 0xDFFF, 0x110000 -> None; 0x10FFFF, 0xE000, 0 -> Some | N2001 |
| 29 | value 255 | conversions in const initializers, including `WIDE + u64(SMALL)` and `i32::round_from(-2.5)` = -3 | K6101 at the first call (6:22) |
| 30 / 31 | panic Overflow / DivideByZero | DYN-001: `u8(300) + 7 / 0` vs `7 / 0 + u8(300)` | N2001 |
| 32 | value 123406627969 | DYN-001: operands converted exactly once, left to right (side-effect log 1234) | N2001 |
| 33 | value 32767 | C4: never-failing pairs and all checked/wrapping/saturating forms in a `!{}` main | N2001 |
| 34 | value 2047 | C4: int->float, f64<->f32, checked/saturating from floats in a `!{}` main; exact checked_from | N2001 |
| 35 | value 8388607 | the four roundings: -2.7 in each mode, ties away (±2.5, -0.5, 254.5 u8, 2.5_f32), 0.49999999999999994 -> 0, 2^52+1, one ulp above an integer (ceil), edges filling i32/i64/u8/u16/u64 | N2001 |
| 36 | panic Overflow | i32::round_from(-2147483648.5): ties away from zero give -2^31 - 1 (ties-to-even would give i32::MIN) | N2001 |
| 37 | panic Overflow | u8::floor_from(-0.5) = -1 (ceil_from gives 0) | N2001 |
| 38 | panic Overflow | `u8(300_u32)` in a `!{panic}` main: a run-time panic, not a compile error (C4) | N2001 |
| 40-42, 44, 45 | reject E5001 | `!{}` function with u32->u8, usize->u32, u64->usize, `i64::trunc_from(x)`, char->u8 | N2001 |
| 43 | value 250 | C4: `u8(5_u32)` and `u8(LIMIT)` (const 255) accepted in `!{}` functions | N2001 |
| 46 | reject E5001 | inferred `panic` from a conversion reaches a `!{}` caller | N2001 |
| 47 / 48 | reject K6103 | `u8(256_u32)` and `i32::trunc_from(NaN)` in constants | K6101 |
| 49 | reject T3001 (provisional) | `u8(true)` | N2001 |
| 50 / 51 | reject `6:5: N2001` (provisional) | `bool(n)`, `char(n)`: not functions | pass |
| 52 | reject T3001 (provisional) | `i32::wrapping_from(2.5_f64)` | N2001 |
| 53 | reject `6:7: P1102` | `n as u32` | pass |
| 54 | reject T3003 | `let wide: u64 = u32(small);`: the result is exactly u32 | N2001 |
| 55 | reject T3001 (provisional) | `i32(x)` with x: f64 (item 3) | N2001 |
| 56 | reject E5001 | `i32::round_from(x)` in a `!{}` function | N2001 |
| 57 | reject E5001 | `u8(300_u32)` in a `!{}` function: constant, but it fails | N2001 |
| 58 | reject E5001 | `let n = 5_u32; u8(n)` in a `!{}` function: a local is not a constant | N2001 |
| 60-65 | reject T3003 | implicit widening in let, argument, operator (i64 + u32), int->float, assignment, return | pass |
| 66 | reject T3002 | `let x: f32 = 16777217;`: a literal is never rounded into a float | pass |
| 67 / 68 | reject T3001 | char in a u32 annotation; u32 array index | pass |

Two lowering gaps block some probes even after the API exists:

- Probes 12, 13 and 24 need u128 literals to lower (bug 3 below).
- The float probes need float literals in function bodies: 17-25, 34-37, and
  the fixed versions of 44, 52, 55 and 56. They stop at CLI0001 today. Float
  constants already run, so 29 does not need this.

**Rejection values.** 50, 51, 53 and 60-68 carry the `line:col` from today's
output. Each was checked to point at the offending token: the value, the
argument, the right operand, `bool`/`char`, `as`, or the index. The others
record only the code, because today's checker cannot produce it. The shims show
where today's conventions put them:

- E5001 at the conversion call (4:31 in 40), or at the call in `main` for 46
  (7:23).
- T3001 at the argument for 49 (6:8).
- T3003 at the call for 54 (7:21).
- K6103 at the failing operation of the twin (4:19 in 47).

**Settled or provisional.** Every settled rejection code follows from an
existing rule:

- E5001: EFF-002 with C4.
- K6103: CST-004.
- T3003: TYP-002, and probe 60 for the same mistake without a conversion.
- P1102: the grammar has no cast expression.

Five probes stay provisional because their code is not decided:

- 55: the decision only suggests T3001.
- 52: it follows 55's suggestion.
- 49: T3001, T3040 and T3003 are all defensible for a bool argument.
- 50 / 51: how a call on a primitive type name that has no conversion is
  diagnosed is not decided.

**Runner at d1c462c:** `10 of 61 settled cases pass (0 values, 0 panics, 10
rejections); 51 fail, 0 timed out; 5 provisional reported separately`.

- The 10 passes are 53 and 60-68. Every implicit-conversion rejection still
  passes.
- Each of the 51 failures stops at N2001 at its first conversion, or at K6101
  for a conversion in a constant (29, 47, 48).
- Of the 5 provisional probes, 50 and 51 pass; 49, 52 and 55 stop at N2001.

## Cross-check (replaces twins)

There are no twins. `check/check.py` replaces them and can be rerun at any
time. It checks every expected value twice, independently of my hand
computation.

1. **Python model.**
   - **Evaluator.** A small evaluator reads each probe's bindings, constants and
     case lines straight from the `.anvl` text, plus main's tail expression for
     panic probes.
   - **Semantics.** It evaluates them with the approved semantics in plain
     Python integers and exact `Fraction` arithmetic:
     - its own IEEE rounding to binary32/binary64: ties to even, subnormals,
       overflow, and the sign of a zero result;
     - its own named rounding on exact rationals (round is ties away from zero);
     - an exact-integer test for `checked_from`.
   - **Effects.** The C4 effect rule is a function of the pair and of whether
     the operand is a constant expression (literals, named constants,
     operators, nested conversions).
   - **Requirements.** Every case must hold, and the bits must add up to the
     value in expected.json.
   - **Mirrors.** 10, 32 and 43 have hand-written mirrors.
   - **Sanity checks.** The script checks that `0.0 * (0.0 - 1.0)` is -0.0 and
     `0.0 - 0.0` is +0.0. It also checks that the two naive-rounding traps
     really trigger in binary64: 0.49999999999999994 + 0.5 = 1.0, and
     (2^52+1) + 0.5 = 2^52+2.
2. **Rust std.**
   - **Transliteration.** The same lines are transliterated into Rust, and each
     conversion is implemented with std:
     - `TryFrom` for exact and checked integer conversions;
     - `as` for wrapping, int->float, f64<->f32 and float saturation;
     - `f64::trunc/round/floor/ceil` for the named roundings (Rust's `round`
       is ties away), then an exact range check through i128/u128;
     - `is_finite() && fract() == 0.0` for float `checked_from`;
     - `char::from_u32` and `u8::try_from(char)`.
   - **Forms not offered.** A form the API does not offer (`T(f)`,
     `wrapping_from(f)`) has no impl, so it would not compile.
   - **Literals.** rustc itself parses the literals.
   - **Requirements.** Rust must agree that every case holds, and must give the
     same value as the Python model (`--values` prints them).
   - **Mirrors.** The three mirrors are written in Rust too.
   - **Output.** The generated source is `check/build/cases.rs`.
3. **Shims with today's compiler.**
   - **Construction.** Each probe is rewritten with every conversion call
     replaced by a stub. The stub takes the same argument type, checks that it
     receives the claimed value, and returns the model's answer or panics
     Overflow.
   - **Effects.** The stub declares `!{panic}` exactly when C4 says that call
     site contributes `panic`. So `u8(5_u32)` gives `!{}`, while `u8(300_u32)`
     and `u8(local)` give `!{panic}`.
   - **Constants.** Constants that call a stub are moved into `main` as lets,
     because calls in constants are K6101 today. Float constants stay
     constants.
   - **Output.** The shims are in `check/shims/`.
   - **Results.**
     - The integer, char and const shims run and print the expected answer.
       This includes 29 (with a float constant), 38 (panics) and 43 (250, with
       `!{}` stubs).
     - The float and u128 shims type-check and stop only at the known
       lowering gaps.
     - The E5001, T3001 and T3003 shims reproduce their codes.
     - The K6103 twins (the conversion inlined as `MAX + 1`) give K6103.
     - For 52 and 55, the shim gives T3003. That is today's convention for an
       f64 passed to an integer parameter, not the suggested T3001.
     - For every rejection, a fixed version is accepted.

   So apart from the conversions themselves, every probe type-checks and has
   consistent effect clauses today.

Result (`check.py /home/claude/td1c/release/anvl`):

```
Rust: 243 case/tail evaluations hold and agree with the Python model value for value; 3 of 3 mirrors agree (std TryFrom / as / f64::trunc,round,floor,ceil / char::from_u32)
227 mask cases and 16 panic tails checked in the Python model.
Shims: 24 run and match, 15 stop at a known lowering gap. Rejections: 12 give their expected value today, 13 reproduce their expected code through a shim or twin, 2 give today's convention for the same mistake (suggested codes).
All checks pass.
```

**Mutation test.** I ran mutated copies of check.py; the real one was not
changed. Each mutation below was caught:

- Python ties-to-even in `round_from`.
- Truncating float `checked_from`, in Python and in Rust.
- Rust `(x + 0.5).floor()`.
- A pair-only effect rule: 43 fails with E5001.
- "Constants are always pure": 38 and 57 fail.
- "Locals are constants": 40-46, 56 and 58 lose E5001.

## Checker bugs found (all still present at d1c462c)

1. **`assert` is silently dropped in source execution.**
   `fn main() -> u32 !{panic} { assert(false); 5_u32 }` prints 5. It should
   panic `AssertionFailed` (prelude contract guide:1367, PAN-001). These
   probes avoid `assert`.
2. **Checker and SSA verifier disagree on constant operators.**
   - These programs give the internal error
     `Source("Verification(Invalid(Effect))")` instead of acceptance:
     - `fn main() -> i64 !{} { -1_i64 }`
     - `fn f() -> u8 !{} { 1_u8 + 2_u8 }`
     - `const TOP: u8 = 254_u8; fn f() -> u8 !{} { TOP + 1_u8 }`
     - a function with no effect clause returning `-1_i64`
   - The checker drops `panic` for operations proved safe on constants (V08),
     but lowering still emits a checked operation.
   - C4 applies the same rule to conversions. So 43 (`u8(5_u32)` in a `!{}`
     function) may hit this when conversions are implemented, unless both
     sides agree.
   - Failing constant operations behave correctly. `255_u8 + 1_u8` in a `!{}`
     function is E5001; with `!{panic}` it panics at run time.
   - The `!{}` probes write -1 as `~0_i8` and i32::MIN as `~2147483647_i32`.
3. **u128 literals do not lower.** `fn main() -> u128 !{panic} { 5_u128 }`
   gives the internal error `MissingFact("integer_literal")`. It should run, or
   at least report CLI0001.
4. **Integer literals typed as floats do not lower.**
   `let x: f32 = 16777216;` gives the same internal MissingFact instead of
   CLI0001.
5. **Float negation fails verification.** `fn f(x: f64) -> f64 { -x }` gives
   `Source("Verification(Invalid(Operation))")`. The probes write negative
   floats as `0.0 - x` and -0.0 as `0.0 * (0.0 - 1.0)`.
6. **Prelude integer constants do not resolve.**
   - `fn main() -> i8 !{panic} { i8::MIN }` gives `2:28: N2001`.
   - spec/prelude.json lists `integer_constants` (i8::MIN ... i128::MAX), and
     LIT-002 says "the exact minimum is written i8::MIN".
   - The probes write minimums as `-127_i8 - 1_i8`.

## Open questions the approved rules leave

- **Codes.**
  - Item 3 assigns no code for `T(f)`. The suggested T3001 differs from what
    today's checker gives for an f64 passed to an integer parameter: T3003,
    since TYP-002 lists float/integer conversion.
  - The same question applies to `i32::wrapping_from(f)` (52, which earlier
    expected N2001) and to `u8(true)` (49).
  - How `bool(n)` / `char(n)` are diagnosed (50, 51) depends on how `T(x)`
    resolves. It could be named functions (N2001) or any primitive type name
    used as a callee (a type error).
- **C1-C6 labels.** Only C4 (effects) is identified. The notes cite the
  decision's item numbers.
- **Named roundings from integer sources.** Is `i32::round_from(5_u32)`
  rejected, as item 4's "float source" suggests? The models reject it; no
  probe tests it.
- **Constant float conversions.** C4's constant exception should also make
  `i32::round_from(2.5_f64)` effect-free in a `!{}` function. The rule reads
  that way, and CST-004 uses the same floating rules. No probe tests this; 29
  covers only the value in a constant.
- **Primitive names as callees.** User code can define `fn u32(x: u8) -> u32`.
  The API needs these names reserved, or a rule for the clash, since there is
  no shadowing.
- **Sources for char.** Which types does `char::checked_from` accept? The
  probes use only u32.

- **NaN payloads.** FLT-003 canonicalizes NaN for arithmetic. Do `f32(x)` and
  `f64(x)` canonicalize, or keep the payload? The probes test only is-NaN.
- **Panic coverage of the roundings.** NaN and infinity panics are probed only
  for `trunc_from` (18, 19). `round_from` / `floor_from` out of range are 36 /
  37; `ceil_from` has no panic probe.
