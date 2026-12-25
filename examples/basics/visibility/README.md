# Visibility probes

Probes for `pub` on structs, fields, enums, functions, consts and type aliases,
written October 12, 2026 against 68d794a (`feat/enums`). The CLI compiles one
module, so these cover only what one file can check. Same format as the main
corpus.

```
python examples/basics/run.py target/release/anvl --dir <this folder>
python examples/basics/run.py target/release/anvl --dir <this folder>/twins
```

## Spec used

- Grammar: `item = ["pub"], (struct | enum | type alias | const | function)`,
  `field-decl = ["pub"], identifier, ":", type, ","`. A variant cannot carry
  `pub`. Record-variant fields use `field-decl`, so the grammar accepts `pub`
  on them.
- NAM-003: declarations are private to their module unless prefixed `pub`.
  NAM-008 / Decision 0015: a private declaration is accessible only from its
  defining module (N2005 otherwise), so everything is visible inside one
  module.
- TYP-005 (Decision 0026 V02): omitted, explicit empty and explicit nonempty
  effect clauses are distinct. A **public function MUST include an effect
  clause**, even `!{}`, and omission is E5003 `missing_public_clause`. Private
  functions may omit it and get an inferred set.
- EFF-002: an explicit clause, `!{}` included, is an upper bound (E5001).
- CON-003 / Decision 0026 V08: a contract-bearing public function always
  carries `panic` (C6001).
- Decision 0047 and the elaborator: "public nominal exports require complete
  interface shape metadata first". This is an implementation gate, not a
  language rule. The spec does not make `pub` types unexecutable in a
  single-module program.

## Probes (20)

| # | Kind | Covers | Today |
| --- | --- | --- | --- |
| 01 | value | pub struct with pub fields | CLI0001 public record interface |
| 02 | value | pub struct with private fields, used in its own module (u64, 2^32 + 5) | CLI0001 public record interface |
| 03 | value | assignment to pub and private fields of a pub struct | CLI0001 public record interface |
| 04 | provisional value | display of a pub record, private field included | CLI0001 public record interface |
| 05 | value | pub enum (unit and tuple variants), match | CLI0001 public enum interface |
| 06 | provisional value | display of a pub enum value | CLI0001 public enum interface |
| 07 | value | pub fns with `!{}`, `!{panic}` and `!{alloc, panic}` | pass |
| 08 | value | `pub fn main` with a clause | pass |
| 09 | value | private fns omit the clause, which is inferred | pass |
| 10 | value | pub constructor, inout mutator and accessor over private fields | CLI0001 public record interface |
| 11 | value | pub enum carrying a pub struct payload | CLI0001 public record interface |
| 12 | value | pub field on a private struct | pass |
| 13 | value | pub const and pub type alias | CLI0001 module shape |
| 14 | provisional value | private struct in a pub fn signature | pass |
| 30 | reject | pub fn without a clause, effect-free body: E5003 | pass |
| 31 | reject | pub fn `!{}` is a real bound: E5001 at `a + b` | pass |
| 32 | reject | a clause inside a parameter's function type is not the fn's own: E5003 | pass |
| 33 | provisional reject | `pub fn pick() -> fn(u32) -> u32 !{panic} { .. }`: the clause attaches to the return type, so E5003 | pass |
| 34 | reject | `pub` on an enum variant: P1102 | pass |
| 35 | reject | pub contract-bearing fn declared `!{}`: C6001 | pass |

Rejections record the `line:col` from today's output. E5003 points at the
`fn` token of the pub item, C6001 at `requires`, and P1102 at the
misplaced `pub`. Each fixed version (clause added, `pub` removed, `!{panic}`)
was checked. 30 and 31 then run, and 32-35 stop only at CLI0001.

## Twins

`twins/` holds each value probe with every `pub` removed. Twin 09 writes out
the inferred clauses, and twin 13 inlines the const and the alias. All 14
twins run at 68d794a and print the expected answers. The three twins of
provisional probes are marked provisional too.

## Status at 68d794a

- Probes: **9 of 16 settled pass (4 values, 5 rejections); 7 fail; 4
  provisional** (14 and 33 pass, 04 and 06 fail).
- Twins: **11 of 11 settled pass; 3 provisional (all pass).**
- All seven failures are the same blocker: the elaborator refuses any module
  with a pub struct or pub enum (`public_record_interface` /
  `public_enum_interface` in `anvl-elaborate/src/lib.rs`). 13 also needs consts
  and aliases (`module_shape`). The twins prove the programs themselves run,
  so removing the gate for single-module programs should turn 01-03, 05, 10
  and 11 green.
- No checker bug was found for visibility. Side finding, outside this feature:
  enum record-variant construction fails. Repro:
  `enum Shape { Rect { w: u32, h: u32, }, Dot, }` and
  `let s = Shape::Rect { w: 3_u32, h: 4_u32 };` give N2001 at `Shape::Rect`,
  but the grammar (`path-primary = path [record-initializer]`) and 6.1 allow
  record variants.

## Out of scope (needs more than one module)

The CLI compiles one module, so these are not probed:

- N2005: accessing a private declaration from another module (NAM-008).
- Reading or constructing a pub struct with private fields from another module.
  The spec does not yet say whether private fields block outside construction
  or access.
- `use`, grouped imports, `as` aliases, `pub use` re-exports and re-export
  cycles (NAM-002, NAM-007), plus N2001/N2003/N2004 import diagnostics.
- Public interface hashing and identity (TYP-007 notes, Decisions 0016/0018/0047).

## Open questions for the owner

1. **Private types in public signatures** (probe 14) and private struct types
   in pub fields: no rule forbids them. They are accepted and run today.
2. **Field visibility semantics.** Answered December 24, 2026 by
   [Decision 0055](../../../spec/decisions/0055-private-struct-fields.md):
   a private field can only be used in the module that declares its struct.
3. **Display of private fields** (probe 04): the provisional display format
   prints every field. Should visibility ever hide one?
4. **Grammar ambiguity with function-typed returns** (probe 33): the EBNF lets
   a trailing `!{...}` belong to either the returned function type or the
   declaration. The parser picks the type, so the declaration needs a second
   clause. For a pub function that rule decides between accept and E5003.
5. `pub` on `main` is accepted. The spec neither requires nor forbids it.

## 2026-10-12 review changes

- 33 is settled: the recursive-descent parser gives the clause to the function type, which fn_values 06-08 rely on.
