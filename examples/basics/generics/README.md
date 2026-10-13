# Generics probes

Probes for generic functions and types, written October 12, 2026 against
a7f55af and rechecked at 68d794a (`feat/enums`), before generic execution
exists. Same format as the
main corpus: `expected.json` holds each answer, and `run.py` runs them.

```
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/generics
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/generics/twins
```

## What is here (46 probes)

| Probes | Kind | Covers |
| --- | --- | --- |
| 01-15, 19-21 | value / panic | one type; several types in one program; twelve types (u8, u16, u32, u64, i32, bool, char, record, enum, tuple, array, Option); generic calling generic; generic returning Option; T known only from a later argument; generic records; swapped type arguments; nesting; user generic enums; recursion at one type; `?` over `Result<T, E>`; arrays of T; `read` and `inout` parameters of type T; a panic inside a generic body; 127 copies from one call (20); `take` of a Copy value keeps it usable (21) |
| 16-18, 22, 23 | value | affine instantiations (text), a recursive generic list through `Box`, and two same-size types with different cleanup (`Box<u64>`, `Box<text>`) |
| 30-47 | reject | GEN-003 restrictions (equality, arithmetic, field access on T), ownership of T inside the body and at the call site, inference (no evidence, conflicting evidence, a generic function bound to a `let` with nothing fixing T), repeat of T, explicit type arguments (not Core-0 syntax), wrong patterns, T used as a concrete type, unrelated parameters, undeclared type names |
| 50-54 | provisional | depend on the owner's decision or an open question: polymorphic recursion directly (50) and through two functions (53), 4.2 million copies (51), display of generic values (52, provisional display format), generic `main` (54) |

Values are chosen to fill their type's width (70000 for u32, 2^32 + 5 for
u64, 65535 for u16, 255 for u8), so a copy reused at a narrower type, or two
type arguments swapped, changes the answer.

Rejections record the expected `line:col` with the code, so a rejection for
the wrong reason at another place fails. 43, 44 and 47 fail today and record
the code only: 43 and 44 should report N2001 at the undeclared `T`, and 47
should report T3004 at `id`.

## Twins

`twins/` holds a hand-specialized version of each value probe: every generic
function and record written out once per type it is used with. A twin must
give the probe's answer whatever compilation strategy is chosen. The twins
check the expected answers independently of the code that will implement
generics.

- At 68d794a, 22 twins run and pass: 01-17, 19-23 (plus the reference 50
  and display 52). Twins 01-15 and 19-21 were written before `take`
  parameters ran, so they use plain (read) parameters for Copy types, which
  gives the same result for Copy values; switching them to `take` would make
  them exact copies of the probes.
- Twin 18 needs record-pattern lowering (destructuring an affine record) and
  is provisional until that runs.
- 50 is not a twin but a reference: what shared code would print for n = 3,
  unrolled by hand. A per-type-copy compiler must reject probe 50.
- 52 is a non-generic version that prints the expected display string today
  (provisional, like the display format).

If copies are made during elaboration, both interpreters run the copies, so
their agreement cannot catch a copying mistake. The twins (and the
independent model under `semantics/independent`) are the independent check.

## Status at a7f55af and 68d794a

- Value probes 01-23: all type-check, then stop at "generic or contract is not
  yet supported by source execution". At a7f55af they also needed `take`
  parameters; 68d794a runs those, so generics are now the only blocker for
  most of them (08 and 18 also need record patterns, like programs/11).
- Rejections: 15 of 18 pass. Three checker bugs fail:
  - 43: `let x: T = 1_u32;` with no `T` in scope is accepted and the
    annotation ignored (also `let x: Foo`, `var x: Foo`).
  - 44: an undeclared type in a signature gives the internal error
    `Source("InvalidCanonicalType")` instead of N2001.
  - 47: `let f = id;` with nothing fixing T is accepted (GEN-002 says let
    bindings are monomorphic).
- Provisional 50, 51 and 53 expect a diagnostic containing "instantiation",
  54 one containing "entry point"; replace with real codes once they exist.

Reject codes are the ones the checker reports today. 32, 37, 38 and 40-42
report the generic type mismatch T3001; a more specific code would be fine if
the spec adds one, with the expected value updated.
