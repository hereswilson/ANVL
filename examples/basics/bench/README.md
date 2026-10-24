# ANVL benchmarks

Six kernels written in ANVL, C, Rust, Zig, Go and Python with the same
algorithm and data layout, plus a generated program for compile-time
measurement. Targets and build modes are in `../PERFORMANCE-GOALS.md`.

| Kernel | Measures | ANVL status at commit 7056dd8 |
|---|---|---|
| fib | function-call overhead | runs at small size |
| sieve | large array writes, branches | reference interpreter's array limit |
| collatz | tight integer loops, calls | 1,000,000-step limit |
| matmul | nested loops over flat arrays | runs at small size |
| heapsort | inout arrays, swaps, loop/break | reference interpreter's array limit |
| particles | records in arrays, signed arithmetic | runs at small size |

Deferred until ANVL has the features: nbody (f64), text scanning (text building,
file input), hash counting (maps), binary trees (allocation at scale).

## Why these languages

- **C (clang)**: the speed ceiling with the same LLVM backend ANVL plans to use,
  plus a checked build (overflow traps) for the like-for-like comparison.
- **Rust**: the stated runtime target, with and without overflow checks.
- **Zig**: ReleaseFast and ReleaseSafe are almost exactly ANVL's proposed release
  mode without and with checks, and Debug uses Zig's own fast backend, the
  model for a Go-speed dev mode.
- **Go**: the stated compile-speed target.
- **Python (CPython)**: the yardstick for ANVL's interpreters, at medium size.

## Sizes

- `small`: smoke test; everything finishes in milliseconds.
- `medium`: for interpreters; CPython takes roughly 0.1–1 s per kernel.
- `full`: for compiled code; CPython would take minutes, so leave it out.

## Requirements

Python 3, plus whichever compilers you want on PATH: `clang`, `rustc`, `zig`,
`go`. Missing ones are skipped. On Windows, `pip install psutil` for peak
memory; clang comes with the LLVM installer (`winget install LLVM.LLVM`), Zig is
a single zip from ziglang.org, and the `c-release-checked` build needs no extra
runtime because it traps. ANVL is found automatically under
`..\..\..\target\{release,debug}`, or pass `--anvl path\to\anvl.exe`.

## Commands

From this folder, pass the CLI you just built with
`--anvl ../../../target/release/anvl.exe` (`anvl` on Unix) before `run` or
`compile` when measuring ANVL. The Windows baseline and toolchain versions are
in [TOOLCHAINS.md](TOOLCHAINS.md).

```
python bench.py run --size full                                        # compiled languages
python bench.py run --size medium --toolchains python,anvl-interp --baseline python
python bench.py run --size small --toolchains rust-release,anvl-interp  # smoke test
python bench.py compile --functions 1000                                # dev and release builds
python bench.py compile --functions 10 --toolchains anvl-interp
```

`run` reports build time, median run time over `--repeat` runs, peak memory and
binary size for each kernel and toolchain, checks every answer, and prints each
toolchain's geometric-mean speed relative to `--baseline` (default `rust-release`).

`compile` generates N small functions (about 10 lines each) in each language,
times a clean build, changes one constant in the middle function, times the
rebuild, and checks both answers.

Results are saved as JSON in `results/`. Generated sources and binaries go in
`work/`, or wherever `--work` points.

Set `ANVL_PROFILE_COMPILE=1` to print elapsed milliseconds for parsing (including
lexing), resolution, type checking, semantic graph construction, elaboration,
SSA lowering and verification, metadata, and admission to stderr. The normal
check/run result stays on stdout. Per-stage times exclude source IO and cleanup;
whole-process measurements include them.
The CLI's ordinary resource profile admits 16,384 declarations. The original
4,096-declaration profile remains available as `CompilationLimits::restricted_programs()`.
Use `python bench.py --anvl <binary> compile --scaling-check` for the 1k/10k
frontend wall-time and peak-memory report (median of five). Per Decision 0054's
2026-10-23 amendment, component stages gate instruction-count growth at 10.5;
component wall time is reported without a gate. The 10.5 wall-time gate applies
to the whole clean native build, including checking, lowering, code generation,
object writing and linking.

## Toolchains (bench.json)

| Language | Release | Release with checks | Dev |
|---|---|---|---|
| C | `c-release` (`-O3`) | `c-release-checked` (overflow traps) | `c-dev` (`-O0 -g`) |
| Rust | `rust-release` | `rust-release-checked` | `rust-dev` (incremental) |
| Zig | `zig-release-fast` | `zig-release-safe` | `zig-debug` |
| Go | `go-release` | (Go never checks overflow) | `go-dev` (optimizations off) |
| Python | `python` (no build step) | | |
| ANVL | `anvl-release` (fill in later) | | `anvl-dev` (fill in later); `anvl-interp` today |

## Rules for the kernels

- Same algorithm and data layout in every language; no parallelism, unsafe code
  or SIMD intrinsics.
- No arithmetic overflow, so checked and unchecked builds give the same answer.
- Compiled inputs are hidden from the optimizer (`black_box` in Rust, `volatile`
  in C and Zig) so the answer can't be precomputed. ANVL's compiler must not
  precompute it either (pass N as an argument once ANVL supports that).
- Expected answers come from `reference.py` (independent Python versions). For
  `particles` at full size, the Rust and Go versions agree with each other, and
  Python confirmed them at a smaller step count.

## Status on October 10, 2026 (2-vCPU Linux cloud VM)

- C, Rust and Go give the expected answer for every kernel at every size.
  Python gives it at small and medium.
- **Zig is unverified.** No Zig compiler was available, so the versions were
  written for Zig 0.15, with a 0.14 fallback for printing, but never compiled.
  Run `python bench.py run --size small --toolchains zig-debug` first and fix
  anything the compiler rejects.
- ANVL's interpreters at commit 7056dd8: see the table above. None of the medium
  kernels finish yet. `compile` works for ANVL only up to about 10 functions: 30
  hit `LimitExceeded(ProvenanceRecords)`, and 1,000 exceed the 64 KB source cap.

### Frontend workers

The CLI uses `available_parallelism()` by default. Pass `--workers 1` to
`anvl check` or `anvl run` for serial compilation. Small definition sets stay
serial to avoid thread startup cost. The library's existing entry points keep
serial scheduling; explicit worker-count entry points use the same ordered
merge and finite budgets. SSA verification runs for every lowered function.

CI compares exit status, stdout and stderr bytes with one and multiple workers
for every basics corpus (`run.py --compare-workers`). Compiler tests also compare
complete semantic/executable/SSA projections and constrained-budget diagnostics.
See [TOOLCHAINS.md](TOOLCHAINS.md) for the October 18 frontend measurements.
