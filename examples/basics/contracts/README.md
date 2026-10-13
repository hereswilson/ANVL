# Contract probes (`requires` / `ensures`)

Probes for CON-001..CON-003, the C6001/C6002/E5002 diagnostics, and the effect
rules that apply to contract-bearing functions (TYP-005, EFF-001, EFF-002).
Written October 12, 2026 against 68d794a (`feat/enums`), before contracts
execute. The layout matches `examples/basics`.

```
python3 examples/basics/run.py target/release/anvl --dir <this folder>
python3 examples/basics/run.py target/release/anvl --dir <this folder>/twins
```

Syntax follows the grammar (`contract-clause = ("requires" | "ensures"),
contract-expression, ";"`, between the effect clause and the body) and the
guide's CONTRACT SYNTAX example.

The CLI prints a contract panic as `program panicked: ContractViolation { phase:
Requires, ordinal: 0 }` (Debug of `PanicPayload`). Settled panic probes expect
only `ContractViolation`. Probes 04 and 07 also pin the phase and ordinal, so
they are provisional.

## Probes (47 files, 50 cases; 17, 23 and 24 each run twice with different arguments)

| # | Kind | Covers | Today |
| --- | --- | --- | --- |
| 01 | value 70000 | requires true, body runs | CLI0001 |
| 02 | panic | requires false runs before a body that would panic DivideByZero | CLI0001 |
| 03 | panic | the second requires is evaluated (first holds) | CLI0001 |
| 04 | panic, prov | source order: of clauses 1 and 2 (both false), clause 1 is reported (`phase: Requires, ordinal: 1`) | CLI0001 |
| 05 | value 140001 | ensures with `result` and parameters | CLI0001 |
| 06 | panic | false ensures after a wrong body | CLI0001 |
| 07 | panic, prov | ensures source order (`phase: Ensures, ordinal: 1`) | CLI0001 |
| 08 | panic Overflow | ensures not evaluated when the body panics (the ensures does not mention `result`) | CLI0001 |
| 09 | panic | ensures run on an explicit `return` (otherwise 70003) | CLI0001 |
| 10 | panic | ensures run on a `?` early return (otherwise 7) | CLI0001 |
| 11 | value 140001 | requires see the inout value on entry; ensures see its final value | CLI0001 |
| 12 | panic | ensures read the updated inout place (otherwise 70001) | CLI0001 |
| 13 | value 80000 | nested field projections; record `==` in ensures | CLI0001 |
| 14 | value 140000 | affine record passed by read: projections and text `!=` move nothing | CLI0001 |
| 15 | value 70001 | `take` parameter: requires project it before the body moves it; ensures project the affine result | CLI0001 |
| 16 | value 70000 | constant in-bounds index is total | CLI0001 |
| 17 | value / panic | `65536 * 65535` proved total; boundary 4294901759 passes, 4294901760 fails | CLI0001 |
| 18 | value 2432902008176640000 | recursion (20!, u64) | CLI0001 |
| 19 | panic | recursion; requires fails at depth n = 3 | CLI0001 |
| 20 | panic Overflow | arguments are evaluated before the requires | CLI0001 |
| 21 | value 70000 | private function, omitted effect clause, contract adds inferred panic | CLI0001 |
| 22 | value 70000 | public contract-bearing function with `!{panic}` and a proved clause | CLI0001 |
| 23 | value 199 / panic | contract on `main` checked against run arguments (200 fails) | CLI0001 |
| 24 | value 70000 / panic | total operators `& \| ^ ~ ! && \|\|` need no proof | CLI0001 |
| 25 | value, prov | constants, a constant's field, and proved constant arithmetic in contracts | CLI0001 module shape |
| 26 | panic, prov | constant bound violated | CLI0001 module shape |
| 30 | reject `5:5: C6002` | requires after ensures (phase_order) | pass |
| 31 | reject `4:5: C6002` | `result` in a requires (result_scope) | pass |
| 32 | reject `7:5: E5002` | call to a `!{}` function | pass |
| 33 | reject `4:14: E5002` | `a / b` partial | pass |
| 34 | reject `5:14: E5002` | `x + 1` partial | pass |
| 35 | reject `5:18: E5002` | `65536 * 65536` proved to overflow | pass |
| 36 | reject `4:15: E5002` | `a[i]` unproved index | pass |
| 37 | reject `4:5: E5002` | `panic` in a contract | pass |
| 38 | reject `4:5: E5002` | `?` in a contract | pass |
| 39 | reject `4:5: E5002` | `box` in a contract | pass |
| 40 | reject `E5002` | `loop` in a contract | **fail: accepted** |
| 41 | reject `E5002` | mutation (writes an inout parameter) in a contract | **fail: accepted** |
| 42 | reject `A7001` | typed hole in a contract | **fail: no code printed** |
| 43 | reject `E5002`, prov | `take` in a contract, then the body moves the value again | accepted |
| 44 | reject `4:14: T3030` | non-bool contract | pass |
| 45 | reject `4:5: C6001` | contract with `!{alloc}` | pass |
| 46 | reject `5:5: C6001` | public `!{}` with `requires true` (CON-003) | pass |
| 47 | reject `3:5: E5003` | public contract-bearing function without an effect clause | pass |
| 48 | reject `10:32: E5001` | `!{}` caller of a private function whose only panic comes from its contract | pass |
| 49 | reject `7:18: E5002` | `LIMIT * 61357` overflows (pairs with 25) | pass |
| 50 | reject `O4001`, prov | ensures read a `take` parameter after the body moved it | accepted |

For every rejection, the same program without the mistake reaches only CLI0001.
Every value and panic probe passes `anvl check` up to CLI0001.

Locations: partial operators are reported at the operator expression. Calls,
`panic`, `?`, allocation, C6002 and C6001 are reported at the start of the
clause (`requires`/`ensures`), not at the offending subexpression. The CLI does
not print C6002/E5002 reasons (`phase_order`, `result_scope`, `call`, ...).

## Twins

`twins/` contains each value and panic probe with its contracts rewritten as
explicit checks at the same points: requires at body entry, ensures after the
result is computed and before every return, including the `?` path. Constants
are written as literals. `assert` and `panic(...)` do not execute correctly at
68d794a (see bugs), so a failed requires panics `Bounds` (out-of-range index)
and a failed ensures panics `InvalidShift`. The twins for 04 and 07 make a later
false clause panic differently, so an evaluation-order mistake would show.
**All 29 twin cases pass today.**

## Bugs found

1. **Contracts may contain loops** (CON-001). Probe 40:
   `requires (loop { break x > 0_u32; });` is accepted.
2. **Contracts may mutate** (CON-001). Probe 41:
   `fn reset(inout x: u32) -> u32 !{panic} requires { x = 5_u32; true }; { x }`
   is accepted.
3. **Contracts may move affine values, and moves inside a contract are
   ignored by ownership flow.** Probe 43:
   `fn keep(take s: text) -> text !{panic} requires take s == "abc"; { take s }`
   is accepted. Writing the same double move inside the body is O4001.
4. Body moves are not tracked into ensures (probe 50, needs an owner decision).
5. Outside contracts: **`assert` is a no-op and `panic(...)` fails to compile.**
   `fn main() -> u32 !{panic} { assert(false); 5_u32 }` prints `5` with exit 0.
   ERR-004 requires `AssertionFailed`. The elaborator lowers the `Primary` node
   to its single child, which drops the `assert`.
   `fn main() -> u32 !{panic} { panic("stop") }` fails with
   `Source("Verification(Invalid(Signature))")`.
6. Outside contracts: `==` on `Option`/`Result` is T3040
   (`fn same(a: Option<u32>, b: Option<u32>) -> bool { a == b }`), but the
   operator table and `operators.json` list Option and Result as
   equality-comparable. User enums work.
7. CLI display: a typed hole prints `Source("source rejected: []")` with no
   A7001, in contracts and in bodies alike.

## Open questions

- **Parameter named `result`.** `result` is not a keyword (SRC-006).
  `fn f(result: u32) -> u32 !{panic} requires result > 0_u32;` is C6002 today.
  In an `ensures`, the return value shadows the parameter. Should this be
  allowed?
- **Blocks and `if` in contracts.** The grammar allows them through `(...)` and
  block primaries. CON-001 lists only literals, total operators, projections and
  constants. `requires (if a > 0_u32 { true } else { false });` and
  `requires { a > 0_u32 };` are accepted today. No probe depends on the answer.
- **Variant constructors** (`Option::None`, `Result::Err(7_u32)`) parse as
  calls, so they are rejected as `call` in contracts. The spec does not say
  whether they count as literals or constants.
- **Ordinal numbering and payload display** (04, 07): 0-based within each phase,
  as in the anvl-ssa tests, is assumed but not specified.
- **Partial operators with one constant operand**, such as `x / 2_u32` and
  `x << 3_u32`, cannot fail, but the "existing exact constant proof" rejects
  them because `x` is not constant. Probes use only clearly partial or fully
  constant cases.

ensures read the current value of each parameter; there is no `old()`. This
is what probes 11 and 12 rely on.

## 2026-10-12 review changes

- 25 and 26 are settled: they wait on constants running, not on a decision.
- 42 is provisional: A7001 vs K6101 order for holes is unsettled (pairs with consts/50).
- 39 overlaps 32: Core-0 cannot allocate without a call.
- 50 stays provisional; 11 and 12 settle that ensures read current values.
