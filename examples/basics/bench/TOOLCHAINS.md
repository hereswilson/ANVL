# Benchmark toolchains and first Windows baseline

Recorded October 10, 2026 (America/Chicago).

Machine: Acer Swift SFG16-72T; Intel(R) Core(TM) Ultra 9 185H; 16 cores / 22 logical processors; 32 GiB installed RAM (31.68 GiB usable).
OS: Microsoft Windows 11 Home 26H2, build 26300.9457. AC power confirmed by Windows BatteryStatus.PowerOnline.

## Versions from a fresh PowerShell process with refreshed PATH

```text
> clang --version
clang version 23.1.3 (https://github.com/llvm/llvm-project 0d261d1ca552c95a8f007e061c787ac7132fbcbc)
Target: x86_64-pc-windows-msvc
Thread model: posix
InstalledDir: C:\Users\Wilson\AppData\Local\Programs\llvm-23.1.3\clang+llvm-23.1.3-x86_64-pc-windows-msvc\bin
Build config: +alloc:rpmalloc

> zig version
0.17.0

> go version
go version go1.27.2 windows/amd64

> rustc --version
rustc 1.99.0 (b940084d7 2026-09-28)

> python --version
Python 3.13.15

```

Python psutil: 7.2.2.

## Installation and source scope

- LLVM 23.1.3 is the newer stable patch offered by winget. The winget MSI waited for Windows administrator consent, so the official portable archive was installed for this account. [LLVM release](https://github.com/llvm/llvm-project/releases/tag/llvmorg-23.1.3).
- Winget offered Go 1.27.0; the official Go 1.27.2 Windows archive was used instead. [Go downloads](https://go.dev/dl/).
- Zig 0.17.0 came from the official Windows zip; no fallback to 0.15.2 was needed. All three downloaded archives were checked against the official SHA-256 values. [Zig downloads](https://ziglang.org/download/).
- LLVM, Zig, and Go binary directories were added to the existing user PATH. Installed executables:
  - `clang.exe`: `C:\Users\Wilson\AppData\Local\Programs\llvm-23.1.3\clang+llvm-23.1.3-x86_64-pc-windows-msvc\bin\clang.exe`
  - `zig.exe`: `C:\Users\Wilson\AppData\Local\Programs\zig-x86_64-windows-0.17.0\zig.exe`
  - `go.exe`: `C:\Users\Wilson\AppData\Local\Programs\go-1.27.2\go\bin\go.exe`
- `rustup update stable` updated stable MSVC to 1.99.0. A rustup override selects stable only for this benchmark directory; the global default was preserved. Rust stable uses LLVM 23.1.1.
- Existing Visual Studio Community 2022 17.14.39 C++ tools and Windows SDK were sufficient. Clang built, linked, and checked all six small kernels; no VS workload changes were needed.
- ANVL was built with `cargo build --release -p anvl-elaborate --bin anvl` at commit `7056dd8cfcd5d055c54969ee96a40e16aa821c3c` using its pinned Rust 1.96.0 (40.76 s). At that baseline, its repository was clean and its toolchain file was unchanged.
- Changes to the six Zig kernels are restricted to stdout: `printResult` helpers use `std.Io.File.stdout().writeStreamingAll(io, text)`; `main` receives `std.process.Init` and passes `init.io`; unused `builtin` imports and old stdout fallbacks were removed. The Zig branch of `generate()` uses the same API and names functions `funcN` instead of `fN` because names such as `f16` shadow Zig primitive types. Kernel algorithms and layouts are unchanged.
- Original hashes were retained for all other files, including `bench.json`, sizes, expected answers, and all C, Rust, Go, Python, and ANVL kernels. Reversing only the Zig I/O changes reproduces the original six Zig files byte for byte.

## Verification

All 72 C/Rust/Zig/Go/Python smoke-test rows passed; [2026-10-10_205109_run.json](results/2026-10-10_205109_run.json).

ANVL interpreter smoke-test results:

| Kernel | Result |
|---|---|
| fib | ok |
| sieve | run failed (exit 1): anvl: reference and checked SSA execution disagree |
| collatz | run failed (exit 1): anvl: execution did not produce a complete outcome |
| matmul | ok |
| heapsort | run failed (exit 1): anvl: reference and checked SSA execution disagree |
| particles | ok |

## Full runtime baseline

`python bench.py run --size full --repeat 5`

All 42 rows passed. [2026-10-10_205504_run.json](results/2026-10-10_205504_run.json). Each ratio uses the median of five runs for each of the same six full-size kernels. Lower is faster; 2x means twice Rust's elapsed time.

| Toolchain | Geometric mean time / rust-release |
|---|---:|
| c-release | 0.872x |
| c-release-checked | 1.248x |
| rust-release | 1.000x |
| rust-release-checked | 1.310x |
| zig-release-fast | 0.958x |
| zig-release-safe | 1.274x |
| go-release | 1.235x |

Dev-mode full runtime was not included by the requested default command; dev-mode build times are below. `anvl-release` was skipped because no build command exists yet.

## Medium interpreter baseline

`python bench.py run --size medium --toolchains python,anvl-interp --baseline python --repeat 3`

[2026-10-10_205640_run.json](results/2026-10-10_205640_run.json). Python passed all six kernels (1.000x against itself). These sizes differ from the compiled baseline, so no Rust-relative Python ratio is reported.

| Kernel | Python median seconds | ANVL interpreter |
|---|---:|---|
| fib | 0.1026 | run failed (exit 1): anvl: execution did not produce a complete outcome |
| sieve | 0.2613 | run failed (exit 1): anvl: execution did not produce a complete outcome |
| collatz | 0.1752 | run failed (exit 1): anvl: execution did not produce a complete outcome |
| matmul | 0.1778 | run failed (exit 1): anvl: reference and checked SSA execution disagree |
| heapsort | 0.1361 | run failed (exit 1): anvl: execution did not produce a complete outcome |
| particles | 0.0809 | run failed (exit 1): anvl: reference and checked SSA execution disagree |

No medium ANVL kernel completed; its geometric mean is unavailable, as anticipated in README.md.

## Build baseline: 1,000 functions

`python bench.py compile --functions 1000`

Both clean and edited builds returned the expected answer for every row. [2026-10-10_210105_compile.json](results/2026-10-10_210105_compile.json).

| Toolchain | Clean build seconds | Rebuild seconds |
|---|---:|---:|
| c-dev | 0.317 | 0.303 |
| c-release | 0.409 | 0.397 |
| rust-dev | 0.717 | 0.543 |
| rust-release | 6.362 | 7.197 |
| zig-debug | 2.410 | 2.306 |
| zig-release-fast | 12.241 | 12.465 |
| go-dev | 0.891 | 0.848 |
| go-release | 0.829 | 0.811 |

## Build baseline: 10,000 functions

`python bench.py compile --functions 10000 --toolchains c-dev,rust-dev,zig-debug,go-dev`

Both clean and edited builds returned the expected answer for every row. [2026-10-10_210235_compile.json](results/2026-10-10_210235_compile.json).

| Toolchain | Clean build seconds | Rebuild seconds |
|---|---:|---:|
| c-dev | 1.387 | 1.313 |
| rust-dev | 9.579 | 6.205 |
| zig-debug | 7.501 | 7.958 |
| go-dev | 2.393 | 2.368 |

## Measurement conditions and limits

The existing runner was invoked with the arguments above through an external capture wrapper. The wrapper leaves the measurements unchanged, retains individual process timings, and stops if a non-ANVL toolchain gives a wrong answer. It lives outside both repositories.

| Invocation | CPU utilization before run | AC power | Individual samples |
|---|---:|---|---|
| `run --size full --repeat 5` | 1.8% | yes | [2026-10-10_205504_samples.json](results/2026-10-10_205504_samples.json) |
| `run --size medium --toolchains python,anvl-interp --baseline python --repeat 3` | 3.8% | yes | [2026-10-10_205640_samples.json](results/2026-10-10_205640_samples.json) |
| `compile --functions 1000` | 3.5% | yes | [2026-10-10_210105_samples.json](results/2026-10-10_210105_samples.json) |
| `compile --functions 10000 --toolchains c-dev,rust-dev,zig-debug,go-dev` | 3.9% | yes | [2026-10-10_210235_samples.json](results/2026-10-10_210235_samples.json) |

Build-time "clean" means the generated program has no local incremental state. Toolchain and global standard-library caches were already warmed by smoke tests. Each clean-build/rebuild time is one measurement.

In the full baseline, 41 of 42 fresh binaries had a first run more than 20% slower than the median of runs 2–5; the worst first/later ratio was 14.9x. Some second runs were also slow. This is consistent with scanning freshly built executables, although the cause was not confirmed. The requested five-run medians reduce that effect; treat this first baseline as provisional. Individual timings are retained for review. Windows Defender exclusions and security settings were not changed.

Peak memory is sampled with psutil; very short processes can finish before a reading. Earlier probe and failed-build JSONs were retained. The tables above link the final successful baseline files; the initial Zig compile failure on primitive-name collisions was fixed and the entire 1,000-function command was rerun.

## Relocation verification: October 11, 2026

The release CLI built from commit `a01af77` was passed explicitly after moving
this corpus into `examples/basics`. Feature probes remain 22/45 and programs
3/11. The small interpreter benchmark remains 3/6, with the same failures
listed above; [relocation smoke results](results/2026-10-11_082414_run.json).
This is a correctness check, not a new timing baseline.

## October 18, 2026: frontend optimization round

Same laptop, AC power, Rust 1.99.0. Whole-process `anvl check` on the unchanged
generated 500-iteration programs; medians of seven samples after warmup. Final
worker and allocator comparisons alternate both size and variant order. Peak
memory is the median psutil peak working set in decimal MB. Starting CPU usage
for the final worker pair was 1.1%; all raw samples and source SHA-256 values
are retained in the linked JSON files.

| State | 1,000 fns | 4,000 fns | 10,000 fns | Peak MB (1k / 4k / 10k) |
|---|---:|---:|---:|---:|
| 288c74bf baseline | 0.499 s | 2.034 s | CLI0001 | 92.5 / 327.3 / — |
| 1: scaling fixes and profiles | 0.453 s | 1.902 s | 4.946 s | 92.3 / 327.2 / 795.6 |
| 2: cached identities and redundant work | 0.382 s | 1.606 s | 4.194 s | 94.5 / 343.4 / 807.2 |
| 3: allocations (serial) | 0.337 s | 1.455 s | 3.794 s | 87.4 / 315.1 / 736.9 |
| 4: forced one worker | 0.338 s | 1.426 s | 3.733 s | 87.4 / 314.5 / 736.9 |
| 4: automatic workers | 0.281 s | 1.175 s | 3.013 s | 89.1 / 319.2 / 741.3 |

Results: [item 1](results/2026-10-18_item1_frontend.json),
[item 2](results/2026-10-18_item2_frontend.json),
[item 3 and allocator trial](results/2026-10-18_item3_frontend.json),
[item 4 and serial control](results/2026-10-18_item4_frontend.json).

The final automatic-worker result improves the starting wall time by 44% at
1k and 42% at 4k. The serial 1k goal (0.33–0.38 s) is reached. The parallel
0.22–0.26 s expectation is missed. The final paired 10k/1k ratio is 10.74;
the separate strict [scaling command](results/2026-10-18_102054_scaling.json)
measured 0.290 / 3.157 s and **fails** at 10.90 versus the unchanged 10.5 gate.
These measurements do not establish the linear-scaling target as met.

Separate allocator trial, without adopting a dependency: mimalloc 0.1.52
(libmimalloc-sys 0.1.49) measured 0.251 / 0.998 / 2.594 s at 1k / 4k / 10k,
25–32% faster than the paired default-heap build. Peaks were 95.1 / 338.7 /
727.7 MB. The trial used a scratch copy; production manifests and lockfile
contain no mimalloc dependency. The earlier higher-CPU pair is retained in
the item 3 JSON as a diagnostic sample. [Allocator source](https://github.com/purpleprotocol/mimalloc_rust).

The CLI ordinary profile admits 16,384 source declarations with finite explicit
downstream limits; `restricted_programs()` preserves the former 4,096 profile.
Generic copies stay excluded from source declaration counts. SHA-256 identities,
authority assets, historical transcripts, probe files and expected answers stay
unchanged; SSA verification is retained.
