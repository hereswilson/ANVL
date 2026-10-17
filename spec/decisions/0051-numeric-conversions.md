# Decision 0051: Explicit numeric conversions

- Status: accepted
- Date: 2026-10-14
- Owner: Wilson (hereswilson)

Owner sign-off: `C:\Users\Wilson\dev\anvl-basics\decisions\OWNER-DECISIONS-2026-10-14.md`, approved in full on 2026-10-14.
The approved contract below is transcribed from that file. Acceptance records
the design; it does not claim implementation or qualification.

C4 preserves Decision 0026 V08: failing constant operands panic at runtime
in function bodies; only a failure in a `const` initializer is K6103.

**C1. Default form.** `T(x)`, T an integer type, x an integer or char: the
exact value, or panic Overflow (INT-001's narrowing constructor).

**C2. Other policies.** From integers:

- `T::checked_from(x)` returns `Option<T>`;
- `T::wrapping_from(x)` keeps the low bits (two's complement);
- `T::saturating_from(x)` clamps.

These never carry `panic`.

**C3. Float to integer.**

- **Named rounding:** `T::trunc_from(f)`, `T::round_from(f)` (to nearest,
  ties away from zero), `T::floor_from(f)` and `T::ceil_from(f)`. Each takes
  an f32 or f64 source. Each rounds, then panics Overflow on NaN, infinity, or
  a rounded value outside T's range.
- **`T(f)` on a float is a compile error.** Its help offers the four named
  forms. The code is to be assigned: the probes suggest T3001; T3003 (missing
  implicit conversion) also fits.
- **`T::checked_from(f)` is exact:** Some(n) only if f is finite, has no
  fractional part (-0.0 gives Some(0)), and n fits T; otherwise None.
- **`T::saturating_from(f)`:** truncates toward zero and clamps; NaN gives 0.
- **Release target:** the x86-64 release target assumes SSE4.1 (x86-64-v2),
  or the code generator emits inline rounding sequences.

**C4. Which conversions carry `panic`.**

- **By type pair:** a conversion carries `panic` when its type pair can fail
  on a 32-bit or a 64-bit target. So u64 to usize needs `panic` even on the
  64-bit CLI.
- **Constant exception (Decision 0026 V08):** when every operand is a
  compile-time constant and exact constant evaluation proves the operation
  cannot fail, it carries no `panic`. Constants here are literals, named
  constants and const-safe expressions of them; locals are not constants.
- **Failing constants:** a constant conversion or operator that does fail
  still carries `panic` and panics at run time in a function body. It is
  K6103 only inside a `const` initializer.
- **Agreement:** the checker and the SSA verifier must apply the same rule.
  Today `fn f() -> u8 !{} { 1_u8 + 2_u8 }` passes the checker and then fails
  in the SSA verifier with an internal error (BUGS.md #27).
  Fix that as part of this.

**C5. Constants.** These forms are allowed in `const` initializers (amend
CST-002); a failure there is K6103.

**C6. Left out.** There is:

- no `as`;
- no bool conversion in either direction;
- no panicking `char(n)` (only `char::checked_from(n)`);
- no `wrapping_from` from floats;
- no unnamed float-to-integer form other than `saturating_from`.

Reserve the primitive type names, so user code can no longer define
`fn u32(...)`.


## Owner clarification: C6 reservation (2026-10-17)

Wilson clarified the approved C6 contract directly in the coding-agent thread on
2026-10-17. The reserved conversion prelude names are exactly `u8`, `u16`, `u32`,
`u64`, `u128`, `i8`, `i16`, `i32`, `i64`, `i128`, `usize`, `f32`, `f64`, `char`
and `bool`. No other type name is reserved; `text`, `unit` and `never` remain
valid value-binding names.

These 15 names are visible prelude names in the value namespace. NAM-005 rejects
their use as top-level function or constant names, parameters, `let`/`var` locals
or pattern bindings, including bindings that hold function values. Report N2002
at the binding and propose a distinct name using the existing naming fix. Field
names and path segments remain allowed (`s.u32` and `a::u32` are unambiguous).
No new diagnostic code is introduced. Protected fixtures, including the
`all-syntax.anvl` local `text` and log-analysis locals `unit`/`text`, remain valid
without edits.
