# Type alias probes

Probes for `type` alias declarations, written October 12, 2026 against
68d794a (`feat/enums`), before aliases run. Same format as `examples/basics`.

```
python examples/basics/run.py target/release/anvl --dir <this folder>
python examples/basics/run.py target/release/anvl --dir <this folder>/twins
```

## What the spec settles

There is no alias section in the guide. These sources apply:

- Grammar: `item = ["pub"], (... | type-alias | ...)` and
  `type-alias = "type", identifier, [generic-params], "=", type, ";"`. So
  aliases may be public and generic.
- Decision 0018: "Type aliases resolve to the checked target type and do not
  create nominal identity." TYP-006: source aliases are never canonical
  types. So aliases are transparent: `Meters` and `u32` are the same type.
- OWN-001 and Decision 0024: aliases do not change Copy status. Decision 0025:
  they do not change place identity.
- TYP-004 still applies after expansion: a struct that stores itself through
  an alias without `Box` is T3006.
- NAM-004: one symbol per name in a scope (N2002). TSG-005: `type` is a
  declaration kind, and generic arity is part of the symbol.
- Decision 0027: public interfaces carry "expanded public aliases".

The spec leaves open: a code for alias cycles, a code for wrong alias arity,
whether a constructor or pattern may be named through an alias (`Pick::Second`,
`Spot { .. }`), and whether an alias may ignore its type parameter.

## What is here (26 probes)

| Probe | Kind | Covers | Today |
| --- | --- | --- | --- |
| 01 | value | alias in let, parameter, return and `main`'s type (u64) | CLI0001 module shape |
| 02 | value | transparency: two aliases of u32 and u32 itself are interchangeable | CLI0001 |
| 03 | value | alias of alias of alias, each used before it is declared | CLI0001 |
| 04 | value | generic `Pair<T>` at u32 and u64 | CLI0001 |
| 05 | value | parameter order: `Swap<A, B> = (B, A)`, `Keyed<V> = Swap<V, u32>` | CLI0001 |
| 06 | value | aliases in struct fields, array elements, alias of a record | CLI0001 |
| 07 | value | aliases of `Option<u32>` and `Result<T, u8>`, with `?` | CLI0001 |
| 08 | value | recursive enum through `type Tail = Box<List>` (TYP-004) | CLI0001 |
| 09 | value | alias of text stays affine; moved with take | CLI0001 |
| 10 | value | alias of a Copy tuple stays Copy; take twice | CLI0001 |
| 11 | value | `pub type` | CLI0001 |
| 12 | value | alias of a function type | CLI0001 |
| 13 | value | aliases in constant types | CLI0001 |
| 14 | value, provisional | display of an alias of a record uses the struct name (provisional display format) | CLI0001 |
| 15 | value, provisional | alias that ignores its parameter (open question) | CLI0001 |
| 30 | reject | no implicit conversion: u32 into `Small = u8`: T3003 | pass |
| 31 | reject | affine alias reused after take: O4001 | pass |
| 32 | reject | alias of an undeclared type: N2001 | **bug**: internal error |
| 33 | reject | struct recursion through an alias without Box: T3006 | pass (code only) |
| 34 | reject | alias and struct with the same name: N2002 | **bug**: internal error |
| 35 | reject | non-exhaustive match on an alias of an enum: T3020 | pass |
| 40 | reject, provisional | `type A = B; type B = A;` | internal error |
| 41 | reject, provisional | `type List = Option<Box<List>>` | internal error |
| 42 | reject, provisional | `Pair<u32, u32>` for a one-parameter alias | accepted |
| 43 | reject, provisional | variant through an alias path, `Pick::Second(..)` | N2001 |
| 44 | reject, provisional | record literal through an alias, `Spot { .. }` | N2001 |

Each rejection's location was checked against the intended token, and each
program without its mistake is accepted (stops only at CLI0001).

## Twins

`twins/` holds each value probe with every alias replaced by its target type
(12 calls the function directly; 13 inlines the constants). All 15 run at
68d794a and print the expected answers (13 settled, 2 provisional).

## Status at 68d794a

Probes: 4 of 19 settled pass (all rejections); 15 fail; 7 provisional
(2 provisional pass: 43, 44). Twins: 13 of 13 settled pass; 2 provisional
pass.

Every value probe type-checks and stops at "module shape is not yet supported
by source execution". Any `type` item blocks execution.

Checker bugs:

1. `type Ghost = Missing;` gives `Source("InvalidCanonicalType")` instead of
   N2001 (32). This is the same bug as generics probe 44 (an undeclared type in
   a signature).
2. Duplicate declaration names give `Source("RejectedInput")` instead of N2002
   (34). This is general: two structs, or two constants, with one name behave
   the same way.
3. Alias cycles and self-reference give `Source("InvalidCanonicalType")`
   (40, 41). Expansion detects the cycle but reports no diagnostic.
4. Wrong alias arity is silently accepted in a `let` annotation (42). In a
   function signature it gives `Source("InvalidCanonicalType")`. Nominal types
   have the same gap: `struct S { v: Option<u32, u32>, }` is accepted.
5. T3006 is reported at 1:1, not at the struct or field (33, and also without
   aliases). That probe records the code only.

## Recommendations for the open questions

- Cycles (40, 41): reject with one code that names the alias path, like K6102
  for constants. "cycle" is a placeholder until a code is chosen. A
  self-referential alias through `Box` is still a cycle, because an alias has
  no identity for `Box` to break; use a struct or enum (08).
- Arity (42): reject. T3001 is a placeholder; a dedicated code would read
  better.
- Constructor paths (43, 44): MAT-002 says variants need their "declared
  qualified path", so the probes expect rejection (today's N2001). If the
  owner allows alias paths, as Rust does, they become value probes (70000 and
  70003).
- Unused parameters (15): allowing them is harmless with transparent aliases.
  Rust rejects them (E0091). The probe expects acceptance until the owner
  decides.
