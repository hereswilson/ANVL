# Decision 0058: count with `for i in 0..n`

- Status: accepted and implemented
- Date: 2026-12-25
- Owner: Wilson (hereswilson)
- Changes: SRC-006, PAR-003 and the grammar. Adds EXP-007.
- Scope: a loop over a range of integers. Loops over lists and other collections
  wait for a decision on reading what they hold in place.

Owner approval: asked on 2026-12-25 whether to add the `inout` and text index
trials, after a list of proposed language changes that ended with "Add `for` loops
over a range of numbers", Wilson replied "yes, add both trials and switch the
library to inout and add for loops".

## Contract

```text
for i in 0..names { ... };      // 0, 1, ... names - 1
for _ in 0..3 { ... };          // three times, with no name
```

1. `start` and then `end` are evaluated once, before the first pass. Changing what
   they were read from does not change the count.
2. The body runs with `i` equal to `start`, `start + 1` and so on while `i < end`.
   If `start < end` is false, it does not run.
3. Both ends have the same integer type, and `i` has it too. A plain number takes
   its type from the other end, so `0..names` counts in the type of `names`. Any
   other type is T3001.
4. `i` is a new, immutable name in each pass, and only the body sees it. It must
   not hide another name (N2002). `_` gives it no name.
5. `continue` goes on to the next number. `break` leaves the loop and carries no
   value. The loop has type `unit`.
6. Counting cannot overflow, not even when `end` is the largest number of its
   type. A function that only counts needs no `panic` in its signature.
7. `for` and `in` are reserved words. `start..end` is part of the loop, not a value.
   A brace after `end` starts the body, as it does after a `while` condition.

The reference interpreter runs this loop directly. SSA gets one new operation, the
next integer. It wraps and needs no check, because the loop only asks for the
number after one that is below `end`.

## Evidence and alternatives

| Choice | Alternative | Reason |
| --- | --- | --- |
| Leave out the end | Include it, or offer both | [Rust](https://doc.rust-lang.org/reference/expressions/range-expr.html) and [Go](https://go.dev/ref/spec#For_range) leave it out. [Dijkstra](https://www.cs.utexas.edu/~EWD/transcriptions/EWD08xx/EWD831.html) gives the reasons: the length is `end - start` and an empty range needs no odd number. Of the 199 `while` loops in this repository's programs, 94 count up by one below a limit, and none of those includes it. |
| Rust's `in` and `..` | `for (i = 0; ...)`, or `for i := range n` | It is short, and it leaves room for `for name in names` later. |
| No step and no counting down | Add both now | `while` still does those. |
| A new operation in SSA | Turn the loop into `while` with a checked `+` | The check could never fail, but the function would need `panic` in its signature. |
| Reserve both words | Accept them as names elsewhere | No ANVL program in the 879 we checked uses either one as a name. |

## Consequences

Every program that was accepted before still is, and means the same.

547 random programs with nested loops, early exits, owned text and range ends that
the body changes gave the answer of a separate Python model, in all three
interpreters or in native code. So did 24 through LLVM and 144 in WebAssembly. The
scanner and parser written in ANVL read the new loop, and give the same tree as the
Rust parser. A pass takes about a quarter less time in the interpreter than the same
`while` loop, and no more in native code.

The rule text changed, so the rule-set hash and every function identity did too.
The values recorded by the native
[stream worker](../../crates/anvl-native/src/shared/stream.rs) were derived again
and matched to the same functions, blocks and host calls as before.
