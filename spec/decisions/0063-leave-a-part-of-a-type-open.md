# Decision 0063: the rest of a type with `_` counts

- Status: accepted and implemented
- Date: 2026-12-26
- Owner: Wilson (hereswilson)
- Changes: adds TYP-010.
- Scope: the type written for a variable. `_` in any other type stays an error.

Owner approval: asked on 2026-12-26 whether the rest of a type with `_` should count, so
that `let n: Option<_> = 5_u32;` becomes an error, or whether `_` should only be allowed on
its own, Wilson answered with a text that a second reviewer had drafted for him: "I approve
item 42 with partial type inference where the surrounding type remains binding. Preserve
existing safety and resource limits."

## Contract

```text
let a: Option<_> = Option::Some(5_u32);      // Option<u32>
let b: Option<_> = 5_u32;                    // T3001: Expected `Option<_>`, found `u32`.
let c: _ = 5_u32;                            // u32
let d: Result<_, text> = Result::Ok(7_u32);  // Result<u32, text>
```

1. `_` stands for a part of the type that the value decides, or for all of it. Everything
   around it has to match, as if the type was written in full.
2. Where `_` stands, nothing is asked of the value. A plain number there is an `i32`, or an
   `f64` with a point, unless a value beside it decides (EXP-008).
3. When several values meet, the first one that has a type decides for the others: the
   branches of an `if`, the arms of a `match`, the elements of an array and the values of
   `break`.
4. A generic struct takes what is open from its fields:
   `let p: Pair<_> = Pair { left: 1_u8, right: 2 };`. Without any type it is still T3004.
5. A part that nothing decides is T3004, as in `let e: Option<_> = Option::None;`.
6. The variable has a complete type. No open part is left in it.

## Evidence and alternatives

| Choice | Alternative | Reason |
| --- | --- | --- |
| The rest of the type counts | Ignore a type with `_`, as before | A type that is written down and not checked misleads the reader. |
| `_` inside a type | Only `_` on its own | `let r: Result<_, text> = Result::Ok(n);` needs the type of the error, but not that of the value a second time. |
| Only for variables | Parameters, results, fields and constants too | Those are what other code relies on, so they stay written out. [Rust](https://doc.rust-lang.org/reference/types/inferred.html) also refuses `_` in the signature of an item. |
| Accept it silently | An error or a warning that names the type, as [GHC](https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/partial_type_signatures.html) does by default | There, a hole in a signature often marks unfinished work. A variable stands next to its value, so the type is on the same line. |

## Consequences

The grammar already allowed `_` in a type, but no rule said what it means, and the compiler
did not compare such a type with the value at all. Of 769 ANVL programs in this repository,
one is refused now that was accepted: the report that asked for this.

62 programs worked out by hand give the expected result or the expected error: in both
interpreters, the lowered form and Cranelift. The checker written in ANVL follows the same
rule. It agrees with the Rust checker on those programs and on 700 random programs in which
half of the written types have a `_`.

A `match` or `loop` whose value is wrong counted as one that never ends, which gave
messages about the type `never`. It has no type now, like any other wrong value.
