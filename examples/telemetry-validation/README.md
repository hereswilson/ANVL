# Bounded telemetry validator

This component is written in ANVL source. The Rust bootstrap compiles it; the
existing runner compares full reference and verified-SSA observations. Run from
the repository root using its pinned Rust toolchain. The `--offline` commands
require the toolchain and locked dependencies to be cached already; for an
authorized initial dependency download, omit `--offline` but retain `--locked`.
See the [repository quickstart](../../README.md) for the starting workflow.

```powershell
cargo run --locked --offline -p anvl-elaborate --features cli --bin anvl -- run examples/telemetry-validation/validator.anvl --admission-budget 100000,10000,128 42 10 100 true true
```

Arguments are `reading low high valid enabled`. This example prints `0`.
The CLI accepts decimal `u8` (0..255) and literal `true`/`false`, with exact arity
and read-only entry parameters. Invalid arguments fail without a result.

| Result | Meaning, in priority order |
| --- | --- |
| 2 | Malformed configuration: low is greater than high, even if unavailable |
| 1 | Invalid reading flag or disabled channel |
| 0 | Reading is within the inclusive bounds |
| 3 | Reading is below the lower bound |
| 4 | Reading is above the upper bound |

The ANVL source has no imports, I/O, declared allocation or panic effects, or
implicit capabilities. This is not a claim of zero compiler/interpreter allocation.
This is a decision component, not a sensor driver, spacecraft system or certified
safety component. No timing, noise filtering, calibration, units or streaming
behavior is implied. The current types deliberately limit readings to one byte.

To package the exact source using the experimental typed Component path, choose
a new output directory. The artifact embeds its producer, so use the
`wasm-package` profile to keep the compiler executable within the 8 MiB limit.

```powershell
cargo run --profile wasm-package --locked --offline -p anvl-wasm -- component examples/telemetry-validation/validator.anvl target/my-telemetry-component --admission-budget 100000,10000,128
```

Packaging and admission do not authorize execution. The separate
[delivery experiment](../../experiments/delivery-vertical-001/README.md) compares
reference/SSA observations with actual Wasmtime and Wasmi execution, all u8 pairs
for six comparisons, the application boundary product and wrong-code controls.
The test host has no imported functions; it is not a replacement for production
host containment or an independent review.
