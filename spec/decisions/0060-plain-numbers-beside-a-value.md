# Decision 0060: a plain number takes the type of the value beside it

- Status: accepted and implemented
- Date: 2026-12-25
- Owner: Wilson (hereswilson)
- Changes: OP-002 and EXP-005. Adds EXP-008.
- Scope: the branches of an `if`, the arms of a `match` and the elements of an
  array. [Decision 0059](0059-plain-numbers-take-the-other-type.md) did the same
  for operators.

Owner approval: asked on 2026-12-25 "Should I add `text::slice`, which copies part
of a text in one step, let a plain number in a branch or an array take the type of
the values beside it (so `if c { 0 } else { n }` and `[0, n]` work), and try out
letting a program read what a box holds without taking it out?", Wilson replied
"yes, add text::slice, the plain number change and the box trial".

## Contract

```text
let at = if found { n } else { 0 };
let size = match limit { Option::None => 0, Option::Some(m) => m, };
let steps = [1, 2, n];
```

1. A plain number is built only from literals without a type suffix, as in Decision
   0059. A block, `if` or `match` that can only give such numbers now counts as one
   too, also beside an operator or in the range of a `for`.
2. When the surrounding code asks for no type, a plain number takes the type of the
   first value beside it that has a numeric type of its own. It does not matter
   which one stands first.
3. If all of them are plain, they default as before: `i32`, or `f64` with a point.
4. The number has to fit. `if small { size } else { 300 }` is T3002 when `size` is a
   `u8`.
5. A value that already has a type is still never converted.

As in Decision 0059, a value that learns its type from its use decides nothing. In
`match k { 0 => 0, _ => make(), }`, for `fn make<T>() -> T`, the number still decides.

## Evidence and alternatives

| Choice | Alternative | Reason |
| --- | --- | --- |
| Look only at the values that meet here | Work it out from the whole function, as [Rust](https://doc.rust-lang.org/reference/expressions/literal-expr.html#integer-literal-expressions) does | Rust also finds the type in later uses, which saves more suffixes. Here the reason is always on the same few lines, and so is the error. |
| Only numbers | Tuples and arrays of numbers too | `if c { (0, 1) } else { (n, n) }` is still refused. It can follow when a program needs it. |
| Leave out several `break` values | Let `break 0` take the type of a later `break n` | A type on the loop does it, as in `let at: usize = loop { ... };`. |

## Consequences

Every program that was accepted before still is, and means the same. `anvl check`
gave the same answer for 883 of 884 ANVL programs before and after. The other one is
the report that asked for this.

45,000 random functions with nested branches, arrays, operators, `break` values and
early returns returned what a separate Python model of the rule predicted, and 4,500
that the model refuses were refused. With the type written on every number, the
compiler from before this change gave the same answers.

Two mistakes were fixed on the way:

- `let v: usize = loop { break 0; };` was refused, because a `break` value never saw
  the type that its loop was asked for.
- Decision 0059 had refused `0 < must(Option::None)`, for
  `fn must<T>(take value: Option<T>) -> T`. It worked before and works again.
