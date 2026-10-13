# Function value probes

Probes for plain named functions used as values: passed as arguments, bound to
locals, stored in records, arrays and `Option`, returned from functions, and
called through any callee expression. Written October 12, 2026 against
68d794a (`feat/enums`), before function values execute. Same format as the
main corpus.

```
python examples/basics/run.py target/release/anvl --dir <this folder>
python examples/basics/run.py target/release/anvl --dir <this folder>/twins
```

## Spec used

- Guide 6.1: `fn(parameter modes and types) -> return !{closed effects}`.
  Function values have no captured environment; closures are deferred.
- Grammar: `function-type = "fn" "(" [parameter-type-list] ")" "->" type [effect-clause]`;
  a parameter type may carry `read`/`inout`/`take`. **There is no lambda or
  closure syntax**: `fn` appears only in `function-decl` and `function-type`,
  and no expression form builds a function.
- TYP-003: function types are structural; effect-set inclusion is checked
  separately and is not value subtyping. TYP-007: the canonical form includes
  each parameter mode, the result and the sorted effects.
- EFF-003 (Decision 0026 V03): a function with fewer effects may be used where
  an otherwise identical function type allows more, **only when that function
  value is checked directly against a contextual function type**. Parameters,
  modes, result and generic identity must be identical. Already-built
  aggregates are not coerced. Calling a function value contributes its declared
  set. EFF-001: function-value summaries feed private effect inference.
  EFF-002: excess is E5001.
- 8.1: function values are not equality-comparable (T3040).
- CST-001: a const type must not contain function values (K6101).
- 6.2 Call rule: the callee synthesizes a function type. ACC-003: the callee
  and arguments are evaluated left to right, exactly once.

## Probes (31)

| # | Kind | Covers | Today |
| --- | --- | --- | --- |
| 01 | value | two functions through one parameter | CLI0001 signature |
| 02 | value | two function parameters, composition order | CLI0001 signature |
| 03 | value | `let` binding (inferred and annotated), then call | internal error, B1 |
| 04 | value | function in a struct field, `s.op(s.arg)` | T3001, B2 |
| 05 | value | array of functions, `ops[i](acc)` in a loop | T3001, B2 |
| 06 | value | function returned from a function | CLI0001 signature |
| 07 | value | parenthesized call as callee, `(pick(b))(x)` | T3001, B3 |
| 08 | value | callee evaluated first and once: `select(inout c)(c)` | T3001, B2 |
| 09 | value | `Option<fn ...>` returned and matched | internal error, B1 |
| 10 | value | EFF-003 widening of a `!{}` function at an argument | CLI0001 signature |
| 11 | value | EFF-003 widening inside an annotated array literal | CLI0001 array element type |
| 12 | value | `fn(inout u32) -> unit`, called with `f(inout acc)` | CLI0001 signature |
| 13 | value | `fn(take text)`, affine argument moved through a value | CLI0001 signature |
| 14 | panic | Overflow inside a function called through a value | CLI0001 signature |
| 15 | value | read `text` argument through a value; prelude `text::byte_len` as a value | O4005, B4 |
| 16 | value | generic higher-order function given a monomorphic function value | T3001, B5 |
| 17 | provisional value | Copy function values (`let g = f;` then use both) | O4002 (checker treats them as affine) |
| 18 | provisional reject | widening a local already typed `!{}` | T3001 (matches) |
| 30 | reject | wrong arity through a value, T3001 | pass |
| 31 | reject | wrong argument type, T3001 | pass |
| 32 | reject | calling a `!{panic}` value inside `!{}`, E5001 at the call | pass |
| 33 | reject | passing a `!{panic}` function where `!{}` is expected, E5001 | pass |
| 34 | reject | inferred private summary includes the value's effects, E5001 | pass |
| 35 | reject | `f == g`, T3040 | pass |
| 36 | reject | parameter mode mismatch (`take` vs read), T3001 | pass |
| 37 | reject | result type mismatch (`u64` vs `u32`), T3001 | pass |
| 38 | reject | missing `inout` marker in a call through a value, T3001 | pass |
| 39 | reject | already-built `[fn ... !{}; 1]` bound as `!{panic}`, T3001 | pass |
| 40 | reject | const of function type, K6101 | pass |
| 41 | reject | generic function passed with no evidence, T3004 | pass |
| 42 | provisional reject | omitted clause in a function *type* read as `!{}`, E5001 | pass |

Values fill their width (70000-range u32, 0xFFF00000 + 70000 for the mask,
2^31 for the overflow), and each probe uses functions that give different
answers if swapped, reordered or called twice. Every reject was checked
against the same program minus the mistake. Each fixed version type-checks and
stops only at CLI0001. The one exception is 41, whose evidence-bearing variant
is probe 16 (bug B5).

Settled value probes keep their function values monomorphic. Only 16 uses a
generic, and only on the higher-order side.

## Twins

`twins/` replaces every function value with a direct call, or with a `u8`
operation code and a `dispatch` function when the probe selects the function
at run time (04-09, 11). Twin 08 spells out the required order: `select` runs
once, and then the argument is read. All 17 twins run at 68d794a and print the
expected answers. Twin 17 is marked provisional only because its probe is.

## Status at 68d794a

- Probes: **12 of 28 settled cases pass (all 12 settled rejections); 16 fail;
  3 provisional** (17 fails, 18 and 42 pass).
- Twins: **16 of 16 settled pass; 1 provisional (pass).**
- 01, 02, 06, 10-14 type-check and stop at CLI0001 (signature / array element
  type). Six fail in the checker (04, 05, 07, 08, 15, 16) and two fail with an
  internal error (03, 09). These failures are bugs B1-B5.

## Bugs found

**B1 (elaborator).** A call through a function value that is not a parameter
returns an internal error instead of CLI0001. Repro:
```
module main;
fn double(x: u32) -> u32 !{panic} { x * 2_u32 }
fn main() -> u32 !{panic} { let f = double; f(5_u32) }
```
gives `Source("MissingFact(\"local_read\")")`. `(if b { double } else { triple })(5_u32)`
gives `Source("MissingFact(\"direct_call\")")`.

**B2 (checker).** A call suffix after a field, index or call suffix gives T3001.
The grammar allows any postfix chain, and 6.2 says the callee synthesizes a
function type. Repro: `let fs = [double]; fs[0_usize](5_u32)` gives T3001 at
the `(`. `s.op(x)` and `pick(b)(x)` fail the same way. `check_source_postfix`
handles `CallSuffix` only at index 0.

**B3 (checker).** A parenthesized callee is mistaken for a direct call.
`(pick(true))(5_u32)` is checked as `pick(5_u32)`, which gives T3001 at
`5_u32`. The call path takes the first `Path` inside the primary as the
callee name.

**B4 (checker).** An argument passed through a function value is treated as
owning, whatever its parameter mode. Repro:
```
module main;
fn measure(f: fn(text) -> usize !{}) -> usize !{} { let t = "abc"; f(t) }
fn main() -> usize !{panic} { 1_usize }
```
gives O4002 at `t`. For a read parameter `t` it gives O4005. This breaks
OWN-003 and 7.2, where read and default arguments do not transfer.

**B5 (checker).** No generic evidence is taken from a function-typed argument.
`apply_any(inc, 1_u32)` with `apply_any<T>(f: fn(take T) -> T !{panic}, take x: T)`
gives T3001 at `inc`. Decision 0018 #4 gathers evidence structurally.

## Open questions for the owner

1. **Are function values Copy?** OWN-001 does not classify function types. 6.1
   says they have no captured environment, but CST-001 lists them beside affine
   storage. The checker treats them as affine (`is_copy` returns false for
   `Function`). Probe 17 assumes Copy. The settled probes are valid either way:
   they never reuse a moved function value.
2. **EFF-003 scope.** Does "directly checking that function value" cover a local
   that already has a narrower function type (probe 18), or only a function
   name? The checker allows only names.
3. **An omitted effect clause in a function type** (`fn(u32) -> u32`) has no
   stated meaning. The checker reads it as `!{}` (probe 42).
4. **Grammar ambiguity.** In `fn f() -> fn(u32) -> u32 !{panic} { ... }` the
   clause can belong to the returned type or to `f`. The parser attaches it to
   the type, so `f` has no clause. 06-08 write both clauses
   (`-> fn(u32) -> u32 !{panic} !{}`), which parses only under that reading.
   Under the other reading, an effectful function type could not be returned at
   all. A sentence in the guide would settle it. See visibility probe 33.
5. **Unannotated array literals of functions** take their element type from
   the first element. `[seven, eight]` (`!{}` then `!{panic}`) gives E5001 at
   `eight`, but `[eight, seven]` is accepted. This is not probed; the spec
   gives no synthesis rule for it.
6. **A generic function as a value with contextual evidence**: `apply(id, 5_u32)`
   where `apply` expects `fn(take u32) -> u32 !{}` gives T3001 today. GEN-001
   ("instantiated freshly at each use") suggests it should instantiate. Not
   probed, because generics do not run. `let f = id;` with no evidence is
   generics probe 47.
