# Decision 0059: a plain number takes the type of the other side

- Status: accepted and implemented
- Date: 2026-12-25
- Owner: Wilson (hereswilson)
- Changes: OP-002.
- Scope: operators whose two sides must have the same type, in functions,
  constants and contracts. Shifts keep their own rule, because their two sides may
  differ.

Owner approval: told on 2026-12-25 that ANVL "types operands left to right, so
`0 < n` is refused today when `n` is a `usize`", Wilson asked "Can we allow the
operands to be that conventional direction?"

## Contract

A plain number is built only from literals without a type suffix, such as `0`,
`-3`, `0.5` or `2 * (1 + 1)`.

1. When one side of an operator is a plain number and the other has a type of its
   own, the plain number takes that type. It does not matter which side it is on:
   `0 < n`, `1 + n` and `7 & mask` now work like `n > 0` does.
2. In a chain such as `1 + 2 + n`, every plain number before `n` takes its type.
3. If the surrounding code already says which type it wants, that still comes
   first. If both sides are plain, both default as before.
4. The number has to fit. `300 < n` is T3002 when `n` is a `u8`.
5. A value that already has a type is still never converted.

One case keeps its old order. In `0 < make()`, for `fn make<T>() -> T`, the call
learns its type from how its result is used, so the number still decides.

## Evidence and alternatives

[Go](https://go.dev/ref/spec#Operators) has the same rule for its untyped
constants, on either side, and also leaves shifts out.

| Choice | Alternative | Reason |
| --- | --- | --- |
| Look at the typed side first | Require `0_usize < n` or `n > 0` | The compiler already accepted a plain number on the right. Which side it is on says nothing about its meaning. |
| Operators only | Also join branches and array elements this way | `if c { 0 } else { n }` and `[0, n]` are still refused. They are separate rules and wait for their own decision. |

## Consequences

Every program that was accepted before still is, and means the same. `anvl check`
gave the same answer for 875 of 879 ANVL programs before and after. The other four
are design sketches with loops over lists, and only their error text changed.

800 random programs gave the same result with plain numbers and with the type
written after each one.
