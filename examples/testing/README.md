# Test an ANVL change

`test` and `verify` are ANVL CLI commands. Run these commands from the repository root with the [build prerequisites](../../README.md#five-minute-quickstart).
Use Cargo's default target directory. On Windows use `./target/release/anvl.exe`
where the commands show `./target/release/anvl`.

```sh
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
./target/release/anvl test examples/testing
./target/release/anvl test examples/testing --filter pages --json
```

## Start with a unit test

[pages_test.anvl](pages_test.anvl) counts 16-byte pages. Its `main() -> bool`
asserts that 17 bytes need two pages and checks 0, 16 and 255 bytes.
Expect one passing file. Dropping the partial page would trip the assertion.

Directory discovery sorts immediate regular `*_test.anvl` files, skips links
and applies a case-sensitive filename substring filter. It scans at most 4,096
entries and selects at most 256 files. Each compiles separately. The runner continues
after a failure. To select any single ordinary test, use
`./target/release/anvl test examples/testing/pages_test.anvl`.

## Try property-based testing and finite verification

```sh
./target/release/anvl test examples/testing/byte_property.anvl --property --seed 17 --json
./target/release/anvl test examples/testing/byte_property.anvl --property --replay 8
./target/release/anvl verify examples/testing/byte_property.anvl --json
```

[byte_property.anvl](byte_property.anvl) splits a byte into two digits below
16 and reconstructs it using wider arithmetic. The same seed repeats 32 distinct
bytes starting with 0, 1, 127, 128, 254 and 255. The default seed is 0.

With the correct mask, all 32 samples and the single replay of 8 pass.
`verify` evaluates all 256 inputs of this `main(x: u8) -> bool`. Its result
covers only that finite domain.

To reproduce a failure, copy the file to a scratch directory. Change the low
mask from `15_u8` to `7_u8` there and rerun the commands with that path.
Seed 17 finds 127 first. Nine extra checks from zero find 8 as the smallest
input returning false. A panic must retain the same payload during shrinking.
Replay runs just 8. Exhaustive evaluation finds 128 failing bytes.

## Check integration with the bank application

[bank_model.anvl](bank_model.anvl) pairs a self-contained copy of the
[bank application's](../basics/programs/08_bank_state_machine.anvl) account
operations with a programmer-written model in ten-unit credits. The
[public regression suite](../../crates/anvl-elaborate/tests/testing_cli.rs)
checks that everything before `fn main(` still matches the application.
After each command the model compares the balance, frozen
flag, unchanged rejection counter and either the returned balance or the exact
rejection, including any shortfall. The application caller counts rejections.

## Explore traces with bounded model-based testing

```sh
./target/release/anvl test examples/testing/bank_model.anvl --model DWFU --depth 3 --json
./target/release/anvl test examples/testing/bank_model.anvl --model DWFU --depth 3 --replay FW
```

Deposit and withdraw move ten units. Freeze and unfreeze change the account
flag. Starting empty, `FW` must reject the withdrawal as frozen. Checking funds
first would instead report a shortfall of ten while leaving the same balance.

The runner calls `main(trace: text) -> bool` in breadth-first order. Expect
1 + 4 + 16 + 64 = 85 passing traces including the empty trace. The first failure
is shortest, with ties resolved in alphabet order. Use distinct ASCII letters,
depth 1–8 and at most 256 traces including empty. Replay must fit that alphabet
and depth. Longer histories remain unchecked. The CLI generates traces.
You supply the expected transitions and the checks in the program.

## Run public end-to-end tests

```sh
./target/release/anvl run examples/basics/programs/08_bank_state_machine.anvl
cargo test --locked -p anvl-elaborate --features cli --test cli --test testing_cli
```

The fresh bank process should print `5430002` and exit 0. The final balance is
100 − 30 + 25 − 90 = 5. Withdrawing 500 from 70 leaves a shortfall of 430.
That withdrawal and the frozen deposit give two rejections. The encoded answer
is 5 × 1,000,000 + 430 × 1,000 + 2. The [CLI suite](../../crates/anvl-elaborate/tests/cli.rs) runs real processes
and checks invalid arguments and diagnostics. The public regression suite
runs the three examples and plants faults in temporary copies. It checks
`AssertionFailed` for rounding pages down and reproduces the faulty mask.
Reversing withdrawal checks fails 9 of 85 traces with `FW` shortest.

## Read failures before expanding coverage

For `test` and `verify`, `--json` writes version 1 to stdout with mode, status,
counts, per-file results and applicable seed, domain or depth. Exit 0 means
`pass`. A false result or panic gives `fail`.
Invalid options, no matches, compilation errors, resource stops or disagreement
between reference and checked SSA interpreters give `incomplete`. Both `fail` and `incomplete` exit 1. Incomplete takes precedence.
For generated failures, inspect `results[].witness` for the original input,
minimum when established and `replay_args` to append to `anvl test FILE.anvl`.
Keep the witness as a regression and add a neighboring boundary case.
For `incomplete`, inspect the error before trusting any earlier witness.
Neither command accepts runtime overrides. Reproduce a resource stop with
`anvl run` separately if you need to investigate limits.

## Run formal verification separately

For the test-only Lean model, use Python 3 and follow the [toolchain setup](../../experiments/mechanized-assurance-001/toolchain.md)
for elan and `leanprover/lean4:v4.33.1` with Lake. Use `python3` if needed.

```sh
python -B experiments/mechanized-assurance-001/test_mechanization.py
```

[Decision 0037](../../spec/decisions/0037-bounded-mechanized-assurance-bridge.md)
limits the seven obligations to terminal partition and deterministic stepping,
normal-return-only ensures, active `inout` commit on complete outcomes, reverse
exactly-once panic cleanup for duplicate-free live lists, host cursor preservation
on mismatch, capacity checks before allocation and fuel exhaustion as incomplete.
The suite checks 72 frozen abstract states and eight mutations. The proofs apply
to that Lean model. Compiler correctness and full language correspondence remain open.
