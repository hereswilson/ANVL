# Main argument probes

Probes for `anvl run FILE.anvl [ARGS...]` passing values to `main`'s
parameters. Written October 12, 2026 against 68d794a (`feat/enums`). Each
case's `args` field in `expected.json` lists the arguments.

```
python examples/basics/run.py target/release/anvl --compare-lowered --dir examples/basics/main_args
python examples/basics/run.py target/release/anvl --compare-lowered --dir examples/basics/main_args/twins
```

Run from the repository root with a freshly built CLI (use `anvl.exe` on
Windows). The argument suite now has 28 probes and 16 literal controls.
Integer arguments through `u128` and `i128` run, including the `u128`
literal control. Cases 20–31 reject the bad input before execution.
Case 16 still distinguishes unsupported float input from working arithmetic.
Passing provisional cases does not settle their format.

## Application feedback on numeric input

The [margin probe](16_f64_margin.anvl) starts one point behind and adds
2.5, for a 1.5-point lead. All three halves are exactly representable.
From the repo root, run both commands with the same freshly built CLI.

```sh
target/release/anvl run examples/basics/main_args/16_f64_margin.anvl --compare-lowered -- 22.5 23.5
target/release/anvl run examples/basics/main_args/twins/16_f64_margin.anvl --compare-lowered
```

At `fbdc63e` the first invocation rejects the arguments before execution.
The [literal control](twins/16_f64_margin.anvl) prints `1.5` with both
interpreters in agreement. Numeric input is a feature request. Keep both
cases provisional until the owner settles the CLI format. If accepted,
also test reversed inputs (3.5), negative values, malformed input and
the policy for non-finite values. Fixed tenths remain suitable for
applications with one-decimal ratings.

The public [viewing score example](https://github.com/hereswilson/cfb-ratings/blob/e32e9915ba1c64342c81491c5541404c34dc6144/scripts/guide.anvl)
also exposes a separate workflow question. A host launches the CLI once
per matchup to preserve checked execution with `--compare-lowered`.
Should one checked program accept multiple independent scalar argument
lists per invocation? The current `run` command accepts one list.
For a future comparison, use `--unwrap --compare-lowered` on separate
rows `3 7 138 13` (95), `21 27 128 4` (90) and `0 7 138 13`
(`Error::Rank`). Require each result and error to stay attached to its
input in both orders. Measure startup and execution separately before
claiming any improvement. No new flag or failure policy is specified here.

## Historical baseline: 2026-10-12 (`68d794a`)

The results below describe that revision, including its then-failing
`u128` literal. Use the commands above for the current results.

### What the spec and code said at the original checkpoint

- The guide, rules, grammar and decisions say nothing about entry-point
  parameters or command-line argument text. The only written format is the
  CLI usage line and error text in `crates/anvl-elaborate/src/bin/anvl.rs`:
  `[SCALAR_ARGS...]`, "decimal u8 and true/false read arguments", "run
  arguments must match read-only scalar entry parameters".
- Today the CLI accepts decimal `u8` (0..255) and `true`/`false` for read
  parameters, and requires exactly one argument per parameter.
- Typed input already goes through `ValidatedValue::from_untyped`, which the
  CLI reports as `argument admission failed: ...`. The library path
  (`pipeline.rs`) maps a count mismatch to `AdmissionError::TypeMismatch`.
  The native scalar contract tests reject out-of-range words and wrong counts
  ("not silently widened").
- TYP-001 (a value of type T is always a valid T) and TYP-002 (no implicit
  numeric, signedness or bool conversion) rule out wrapping, truncation and
  treating `1` as `true`.
- Integer types (guide line 987): i8/i16/i32/i64/i128, u8/u16/u32/u64/u128,
  usize. The CLI runs with a 64-bit target, so usize is 64 bits.

Assumed argument text: plain decimal, with a leading `-` for negative signed
values. The CLI only treats arguments starting with `--` as flags, so `-128`
reaches the program.

### What is here (27 probes)

| # | Args | Expect | Covers | Today |
| --- | --- | --- | --- | --- |
| 01 | 255 0 | 255 | u8 max, zero | pass |
| 02 | 65535 0 | 65535 | u16 | fail (u8 only) |
| 03 | 4294967295 0 | 4294967295 | u32 | fail |
| 04 | 2^64-1 0 | 18446744073709551615 | u64 | fail |
| 05 | 2^128-1 0 | u128::MAX | u128 | fail |
| 06 | 2^64-1 0 | 18446744073709551615 | usize (64-bit) | fail |
| 07-11 | min max | -1 | i8, i16, i32, i64, i128 min + max | fail |
| 12 | true false | 70000 | bool arguments in order | pass |
| 13 | 70000 true -5 255 65535 | 4295108298 | five types bound by position | fail |
| 14 | 70000 70000 | panic Overflow | full-width arguments reach checked arithmetic | fail |
| 15 | -70000 3 | -210001 | negative i32 used in arithmetic | fail |
| 20-31 | see below | reject, provisional | bad arguments | rejected, but not in the expected form |

Rejections, all provisional: 20 u8 `256`; 21 u32 `4294967296`; 22 u64
`18446744073709551616`; 23 i8 `-129`; 24 i64 `9223372036854775808`; 25 u32
`-1`; 26 u32 `12x`; 27 u32 `` (empty); 28 bool `1`; 29 one argument for two
parameters; 30 two arguments for one parameter; 31 one argument for a
parameterless `main`.

The value probes are not provisional. The only assumption is the argument
text above.

### Why the rejections are provisional

Nothing specifies the message or code for a bad argument. That a bad
argument must be rejected before execution follows from TYP-001/TYP-002 and
the runtime's typed input admission. The runner's `reject` kind needs the
text "admission failed", so each probe expects `argument admission failed`,
the CLI's existing wording for typed argument errors. Today every one of
them exits 1 with a different message (for example `expected decimal u8
argument (0..255)` or `run arguments must match read-only scalar entry
parameters`), so they show as PROV-FAIL. Once the owner picks a message or
code, update the values and clear `provisional`.

### Twins

`twins/` holds a parameterless `main` with each argument written as a
literal (minimum signed values as `-MAX - 1`, because `-128_i8` is rejected
with L1012). 14 of 15 twins run and pass. Twin 05 is provisional because no
u128 literal runs today (bug below). Probe 05 itself has no u128 literal, so
it can pass once the CLI parses u128.

### Bug found

- **u128 literals do not run.**
  `module main; fn main() -> u128 { 5_u128 }` fails with the internal error
  `source admission failed: Source("MissingFact(\"integer_literal\")")`
  instead of running or giving a readable CLI0001. `CheckedScalarLiteral`
  (`crates/anvl-type/src/lib.rs`, `integer()`) has no U128 case, so no
  literal fact is recorded. `5_i128` runs.

### Open questions

- Argument text beyond plain decimal: are `+5`, `007`, `0x10`, `1_000` or
  `5_u32` accepted? (Today `007` is accepted for u8.) Not probed.
- Other parameter types: char, f32/f64, text (a read `text` parameter
  returned from `main` is O4005 today), unit, arrays, records, Option. Not
  probed.
- `take` or `inout` parameters on `main`: rejected today ("read-only scalar
  entry parameters"). An `inout` entry parameter has a defined final-value
  observation in the runtime (Decision 0031), but no CLI form. Not probed.

### 2026-10-12 review changes

- 06-11, 13 and 15 are provisional: nothing specifies the argument text (leading `-` for negatives) or the CLI's target width; confirm before settling.
- Twin notes say minimum values are written as `-MAX - 1`.
