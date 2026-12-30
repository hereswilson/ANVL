# ANVL benchmarks

Six kernels written in ANVL, C, Rust, Zig, Go and Python with the same
algorithm and data layout, plus a generated program for compile-time
measurement. See [Developer Alpha priorities](../PERFORMANCE-GOALS.md#developer-alpha-priorities)
for the comparison order, targets and limits.

| Kernel | Measures | Full workload |
|---|---|---|
| fib | function-call overhead | recursive Fibonacci of 40 |
| sieve | large array writes, branches | primes below 50,000,000 |
| collatz | tight integer loops, calls | starting values below 1,000,000 |
| matmul | nested loops over flat arrays | two 600 × 600 matrices |
| heapsort | inout arrays, swaps, loop/break | 2,000,000 elements |
| particles | records in arrays, signed arithmetic | 10,000 particles × 10,000 steps |

All six run with the experimental ANVL LLVM backend on x86-64 Windows
and Ubuntu. The n-body, text scanning, hash counting and binary tree
workloads are still proposals.

## Common task comparisons

These optional checks follow the [common task research](../../../research/feature-comparison-and-prospects-2026.md#common-task-research).
They leave the six kernels, goals and ratios unchanged. Only the decimal
task below has a driver here. The other comparisons are proposed controls.

### Parse unsigned decimal rows

From this directory, use Python 3.11+, a freshly built native-capable ANVL
CLI and an empty work directory. This uses the same Cranelift development
build flags as `anvl-dev`. On Windows give the output an `.exe` suffix.

```bash
set -e
ANVL=/absolute/path/to/anvl
work=/absolute/path/to/empty-work
python3 -B -m unittest test_parse_decimal
"$ANVL" build parse_decimal.anvl --native --native-opt none -o "$work/parse_decimal"
python3 -B parse_decimal.py --anvl-exe "$work/parse_decimal" --repeat 5
```

Omit `--repeat` for correctness alone. [The driver](parse_decimal.py) writes
regular UTF-8 files and invokes the package with `--unwrap --input FILE`.
[ANVL](parse_decimal.anvl) reads one or more LF-terminated rows of ASCII
digits. Leading zeros are allowed. Each value and the sum must fit in
`u64`. The full file repeats `0\n7\n42\n1000\n12345678\n4294967295\n`
2,048 times. Each 32-byte block sums to 4,307,314,022. Expect 65,536 bytes,
12,288 rows and a sum of 8,821,379,117,056. The [tests](test_parse_decimal.py)
also check these answers with Python integers.

Check the exit code and both streams on every launch. Success prints
`Totals { count: 12288, sum: 8821379117056 }` plus LF for the full input.
Failure exits 1 with empty stdout and the exact error on stderr. Check
empty input, a blank row, a plus sign, CRLF, embedded NUL, a non-ASCII digit,
missing final LF, overflow and a malformed last byte. Offsets start at zero.
Value overflow points to the offending digit, sum overflow to the LF and
missing LF to end of input. A panic cannot satisfy a rejection check.

Only after all controls and one correct full launch does the driver collect
repeats. JSON includes package and input hashes and individual whole-launch
seconds from `bench.measure`. This includes source rechecking, file input,
worker isolation and output through exit. Fixture creation and the initial
build are outside the samples. Measure parser-only cost separately inside
each implementation before drawing conclusions about parsing speed.

### Controls for later comparisons

- **Blood workloads.** For the Arm Linux comparison with Rust, C, .NET
  NativeAOT and AArch64 assembly, match hardware, input bytes, errors,
  outputs and timing boundaries. Report checked parsing separately from
  padded, sentinel or unsafe variants. For `u64` sorting check all keys,
  including duplicates and extrema, against a separately sorted list.
  For CSV, group `a,2`, `b,0`, `a,3` and require sums 5 and 0, then spoil the
  last row. Agree on duplicate keys, numbers and serialized bytes before
  timing JSON parsing and writing. Defer HTTP pending network approval.
  For keep-alive, separate connection setup and match request counts,
  concurrency, response bodies and errors.
- **Zerolang relaxed SIMD.** A trap proof with an opaque multiply-add
  leaves the value open. Check binary32 `(1 + 2^-13) × (1 - 2^-13) - 1`.
  The exact product is `1 - 2^-26`. Fusing gives `-2^-26`, while rounding
  the product to 1 first gives `+0`. Under the relaxed contract accept
  both outcomes and reject `+2^-26`. Keep ANVL's exact checks.
- **Bandage change reports.** Give two modules a function named `parse`,
  test only one and add then remove an import cycle. Check diff-only
  findings, cycles and test reach against resolved calls and a clean test
  run. Bandage reports missing 884 of 1,237 items the Blood compiler
  marked dead. Name-based findings are advisory. Always run the tests.
- **Service requirements.** Add a service call to a leaf, then remove it.
  Track the requirement through an unchanged helper to the Blood root.
  In ANVL check declared effects and host grants separately. Require denial
  without a grant and check that the repaired graph drops the requirement.
- **Mutation edits.** Change a local counter from 4 to 5, then move the
  update into a helper. Compare Blood local reassignment, plain `mut`
  arguments and implicit mutable dot receivers with ANVL `let`, `var` and
  explicit `inout`. Omit and restore the plain-call marker. Count changed
  sites, unrelated diagnostics and errors left after repair. Check the
  caller's final value each time the program succeeds.

## Compiler workload

From the repository root, point `--anvl` at a freshly built Rust bootstrap CLI.
On Linux omit `.exe`. Each command runs one profile with no fallback.

```powershell
python -B examples/basics/bench/bench.py --anvl target/release/anvl.exe compiler --repeat 3
python -B examples/basics/bench/bench.py --anvl target/release/anvl.exe compiler --toolchain anvl-dev --repeat 3
python -B examples/basics/bench/bench.py --anvl target/release/anvl.exe compiler --toolchain anvl-compact --repeat 3
python -B examples/basics/bench/bench.py --anvl target/release/anvl.exe compiler --toolchain anvl-release --repeat 3
```

Each trial checks and runs the [ANVL scanner](../../bootstrap/lexer.anvl)
on `let x`, checks every token and trivia width of the complete
[quickstart](../../quickstart.anvl) against a hand-counted LF fixture
(`quickstart_run`), verifies a leading BOM diagnostic, then edits the entry to append
`?` before scanning. The edited result must contain the extra token. The same
source path must reject a missing binding pattern with P1101 at the edit
and produce the original result after restoration. Inputs and edits use a
temporary directory. A failed phase stops the command without a score.

Each successful command saves a JSON report under `work/results/` (or
`<--work directory>/results/`) with raw seconds, sampled parent peak bytes
when available, and phase medians. Checks measure `anvl check --std`.
The default `anvl-interp` runs include compilation, both interpreters and
lowered comparison. Native profiles measure builds and fresh executable
launches separately. All times include process startup and file I/O.

On supported x64 hosts, `anvl-dev` uses the Cranelift development package.
`anvl-compact` uses the LLVM [isolated-release profile](../../../README.md#build-a-compact-executable)
and requires a CLI built with the compact launcher. The older `anvl-release`
uses LLVM with source rechecking at launch. The scanner uses text, allocation
and panic, outside the freestanding scalar `native-release` subset.
This exercises one ANVL frontend component compiled by Rust's bootstrap CLI.
The six-kernel series and ratios exclude this workload.

### Proposed native code generation comparison

For the [Blood follow-up](../../../research/feature-comparison-and-prospects-2026.md#blood-and-direct-native-code-generation),
use the scanner above and a [compiler self-build](../../bootstrap/README.md#compare-the-compiler-stages)
as a system workload. Hold out the parser. Compare each change against its own
baseline, dev against dev and release against release. Fix the inputs, target,
SDK, optimization, workers and isolation. Report external peers separately.

For the backend alone, report retired instructions and wall time separately.
State whether the input is verified shared lowering or compiler steps.
Where observable, time LLVM text serialization, file transfer, parsing,
optimization and object emission separately. Mark unobservable phases unavailable.
Time both a clean build and an edit through the first correct result, including
verification, linking and startup. Record peak memory, deployed bytes and
execution time.

Require hand answers and agreement across the reference, SSA and lowered
interpreters. Keep a snapshot across a write and check its old value. In a
separate case, force an out-of-bounds access and check the exact panic site.
Preserve effects and allocation traces. Stop on any mismatch.
Alternate run order and report the spread. Keep the simpler path if end-to-end
gains fall within noise or fail on the holdout.

## Private native stream replay

On Windows x64 with the pinned SDK and PowerShell 7.3 or later, build a
fixed CSV controller from the repository root. Use a fresh local build
directory. The builder writes `csv.exe` and `csv.json` without running them.

```powershell
cargo build --release --offline --locked -p anvl-elaborate --features cli --example stream_worker
$build = Join-Path $PWD 'target/stream-build'
./target/release/examples/stream_worker.exe csv $build
```

Supply `$imageSha` and `$manifestSha` as separate SHA-256 pins recorded
from the trusted build, independent of the files being replayed. Use an
absolute local `$inputFile` and an unused absolute `$newOutput` path under
an existing directory. Launch only through the supervisor.

```powershell
pwsh -NoProfile -File ./examples/basics/bench/stream/run.ps1 csv $build $imageSha $manifestSha $inputFile $newOutput
```

The supervisor uses a fresh AppContainer and Job. Check the process report,
exit code, `stdout.bin`, `stderr.bin` and `worker.json` against an independent
fixture. Exit 125 denotes a stop or infrastructure failure. For the fixed
default LOG controller use `log` in both commands and its own two pins.
This private replay does not qualify either backend or change the CLI default.

## Deployment efficiency

How long does the [telemetry validator](../../telemetry-validation/validator.anvl)
take to return its first answer? Run from the repository root on Windows or
Ubuntu x64 with the [pinned SDK and compact launcher](../../../README.md#build-a-compact-executable),
cached dependencies, Python 3 and Node on PATH (tested with Node 26.15.0 on
Windows). The helper builds the launcher and CLI with `--locked` and sets
`ANVL_RELEASE_LAUNCHER` for that build. Use its printed CLI path before another
Cargo build replaces it. The examples assume the default target directory.
For repeated measurements of unchanged artifacts, rerun only the final command.
The build steps need unused output paths because the demo writes a fixed HTML path.

```powershell
$ErrorActionPreference = 'Stop'
if ((Test-Path target/telemetry.html) -or (Test-Path target/telemetry.exe)) { throw 'Use fresh outputs' }
$env:CARGO_NET_OFFLINE = 'true'
$cli = python tools/build_compact.py
if ($LASTEXITCODE) { throw 'Compiler build failed' }
node examples/telemetry-validation/browser/build.mjs
if ($LASTEXITCODE) { throw 'Page build failed' }
& $cli build examples/telemetry-validation/validator.anvl --native --llvm --release --native-opt speed -o target/telemetry.exe
if ($LASTEXITCODE) { throw 'Native build failed' }
python -B examples/basics/bench/deploy.py --page target/telemetry.html --native target/telemetry.exe --repeat 9
```

```bash
set -e
test ! -e target/telemetry.html
test ! -e target/telemetry
export CARGO_NET_OFFLINE=true
cli=$(python3 tools/build_compact.py)
node examples/telemetry-validation/browser/build.mjs
"$cli" build examples/telemetry-validation/validator.anvl --native --llvm --release --native-opt speed -o target/telemetry
python3 -B examples/basics/bench/deploy.py --page target/telemetry.html --native target/telemetry --repeat 9
```

[deploy.py](deploy.py) checks all ten native answers before timing. Each pair
starts fresh processes, alternating the order without flushing caches. Native
runs `42 10 100 true true` and must print `0`. [Node](deploy-wasm.mjs) checks
the same first call and nine more answers outside the first-result interval.
The full sequence is `0 0 0 0 1 1 2 2 3 4`. A failed check stops the run.

### Telemetry on Windows x64, December 16, 2026

[Nine pairs](results/2026-12-16_deployment-windows-x64.json) on a Core Ultra 9
185H with Python 3.13.17 and Node 26.15.0. These diagnostic intervals cover
different work and cannot rank engines or browsers.

| Interval | Median ms | Range ms |
|---|---:|---:|
| Compact LLVM launch through exit, including isolated worker | 185.529 | 176.957–201.679 |
| Node launch through exit, including helper and checks | 54.903 | 47.995–69.988 |
| Within Node, local page read through first Wasm result | 0.625 | 0.560–0.749 |

The executable was 830,588 bytes. The 9,970-byte page includes the adapter and
base64 encoding of the 711-byte import-free Core module. The browser or Node
runtime is external. Node reads the payload without running the page scripts.
Phase medians were 0.309 ms to read and decode, 0.187 ms to compile, 0.043 ms
to check imports and instantiate, and 0.080 ms for the first call. The total
uses each trial’s own duration. Warmed throughput remains a separate question.

Polling uses optional `psutil` on Windows and `/proc` on Linux. Median sampled
peaks were 6,639,616 bytes for the native parent alone and 64,778,240 for Node.
Treat these as lower bounds. Polling can miss a short process’s peak and
excludes the native worker. In trials 1, 4 and 8 the Node reading fell below
its own post-call RSS snapshot (median RSS 64,057,344 bytes). Avoid comparing
these peaks. Exported linear memory capacity after the first call was 65,536
bytes. Missing memory exports and unavailable peak readings appear as `null`.

For a separate local Chrome 158.0.8127.108 check, first confirm the original
page displays `42`, `In range` and `Code 0`. In a copy add just
`    document.documentElement.dataset.resultMs = performance.now();` on a new
line immediately after the final `render();` in the initial setup (four spaces
of indentation, LF, 10,037 bytes total). Run each page with a fresh empty
profile and its absolute local file URI.

```text
chrome --headless --disable-background-networking --no-first-run --no-default-browser-check --user-data-dir=<fresh-profile> --dump-dom <file-uri>
```

Check the same display each time. Five navigation-to-result DOM readings from
`data-result-ms` were 65.5, 58.7, 62.2, 57.8 and 49.6 ms (median 58.7 ms).
This excludes browser launch and does not measure paint. Chrome logged missing
extension registry paths on each run. All six invocations exited successfully.

## Compact packages, December 13, 2026

The [compact compiler build](../../../README.md#build-a-compact-executable)
moves source admission to the build and embeds a typed description of the
worker's inputs, results and panic sites. Cargo can reuse the launcher.
Each invocation stages the worker afresh and starts a new isolated process.
The [samples](results/2026-12-13_compact-windows-x64.json) include the original
Windows x64 binaries from `0788c4c` and the new `anvl-compact` mode. All
configurations ran in the same session on the same Intel Core Ultra 9 185H.

| Full workload | Original ms | Compact ms | Less time | Checked Rust ms | Compact / checked Rust |
|---|---:|---:|---:|---:|---:|
| fib | 657.1 | 558.6 | 15.0% | 420.1 | 1.33× |
| sieve | 633.6 | 605.6 | 4.4% | 360.6 | 1.68× |
| collatz | 490.9 | 391.0 | 20.3% | 230.3 | 1.70× |
| matmul | 544.9 | 454.0 | 16.7% | 277.3 | 1.64× |
| heapsort | 660.8 | 542.4 | 17.9% | 675.2 | 0.80× |
| particles | 408.3 | 312.9 | 23.4% | 120.5 | 2.60× |

The geometric mean of the six median time ratios fell by 16.5%.
The ratio to checked Rust went from 1.83× to 1.53× in this session.
The [original session](#windows-x64-december-13-2026) used different load
conditions. The 1.10× overall and 1.50× worst-case targets remain open.

| Control | Compact time / control time, geometric mean |
|---|---:|
| Rust with overflow checks | 1.53× |
| Clang with overflow traps | 1.69× |
| Zig ReleaseSafe | 1.70× |
| Go | 1.72× |
| Rust release | 2.11× |
| Clang release | 2.47× |
| Zig ReleaseFast | 2.26× |

**Startup and size.** With small inputs to the same full-size binaries,
median launch through exit dropped from 255 to 183 ms and p95 from 288
to 216 ms (36 timed runs per version). The new compiler's source-retaining
packages took 218 ms at the median. Small inputs include some computation.
They help estimate fixed costs. The median file shrank from 18,787 kB to
809 kB (95.7% smaller), below Go's 2,514 kB. The median of per-kernel
peak parent working sets went from 78.2 to about 6.25 MiB. Total memory across
the parent and worker still needs measurement.

**Method.** One warm-up plus nine timed launches for each of 54 full
cases, with rotating toolchain order and alternating kernel order. The
small-input comparison used six timed launches after warm-up for all
18 combinations. All 666 invocations returned the original expected answer
with exit code zero and empty stderr. Input and executable hashes stayed
unchanged. Each launch started on AC with system CPU below 20% and at least
2 GiB available. CPU peaked at 80% during full runs. No samples were
discarded. The first and last four rounds showed 15.3% and 17.2% less time
respectively. Small differences such as sieve's are less conclusive.

**Build cost.** At 1,000 functions the median Windows development build took
591 ms, a one-function edit took 562 ms and the edit plus execution took
1.06 s (five rotated passes). Cranelift keeps the development package.
The compact package uses a one-time launcher build and stores a copy of
that launcher in the compiler. A repeat build with unchanged inputs reused
both Cargo artifacts. The first Windows prototype took 3 min 25 s to build
the launcher from a clean cache.

The 1k release comparison and larger build samples coincided with other
compiler workloads. CPU usage during individual builds varied substantially
despite the load checks. Treat their times as diagnostic. These measurements
do not establish a release build speedup. The generated 10k program initially
exceeded the 4 MiB metadata limit. Sharing each function's identity across
its panic sites reduced the metadata to 1,655,179 bytes. The 110,006-line
program returned the expected answers before and after changing one constant
in all five development builds and the compact LLVM build.

**Ubuntu x64 under WSL.** We compared the two package formats from the
same new compiler. All 216 launches matched their expected answers, with
one warm-up and eight timed runs per case. Median file size fell from
16.37 MB to 1.35 MB. Small inputs took 66.7% less time by geometric mean
across the six kernels. Full inputs took 8.3% less time on that measure,
but sieve, heapsort and particles had higher medians. Host load varied
sharply during this run. Repeat on an idle Linux host before drawing
conclusions about full workloads.

## Windows x64, December 13, 2026

[Samples and versions](results/2026-12-13_windows-x64.json) from an Intel Core
Ultra 9 185H on AC power. Times are median milliseconds from process launch
to exit. The last two ratios use checked Rust as the denominator. GM is the
geometric mean of the six ratios. Lower is faster.

| Compiler | fib | sieve | collatz | matmul | heapsort | particles | GM | Worst | Median KiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| anvl-release | 789.4 | 683.4 | 598.4 | 676.0 | 766.6 | 500.7 | 1.82 | 3.10 | 18346 |
| rust-release-checked | 510.4 | 393.4 | 287.0 | 374.9 | 653.4 | 161.4 | 1.00 | 1.00 | 129 |
| c-release-checked | 515.6 | 378.8 | 245.6 | 279.1 | 592.5 | 146.1 | 0.89 | 1.01 | 141 |
| zig-release-safe | 472.9 | 386.0 | 266.7 | 341.2 | 486.7 | 158.7 | 0.91 | 0.98 | 965 |
| rust-release | 392.8 | 365.3 | 166.8 | 249.0 | 653.0 | 147.9 | 0.80 | 1.00 | 129 |
| c-release | 375.7 | 361.9 | 158.0 | 140.9 | 372.6 | 127.9 | 0.63 | 0.92 | 141 |
| zig-release-fast | 354.6 | 380.8 | 162.9 | 155.2 | 495.6 | 126.2 | 0.67 | 0.97 | 853 |
| go-release | 595.6 | 367.3 | 238.4 | 247.5 | 432.4 | 186.5 | 0.88 | 1.17 | 2455 |

All 48 release cases passed one warm-up and eight timed runs apiece.
The independent reference matched all 18 original answers across the three
sizes. The full ANVL and Go executables also produced the small answers when
given the small inputs. For this run an external driver rotated toolchain
order, reversed kernel order on alternate rounds and checked file hashes
across pauses. Each sample started below 20% system CPU with at least 2 GiB
available. Load changed during some runs, peaking at 85%. The first and
second four rounds gave 1.88× and 1.75× for ANVL. Treat close rankings
as uncertain. The standard runner below groups repeats by executable.

**Where to improve.** ANVL missed both [runtime targets](../PERFORMANCE-GOALS.md#targets)
of 1.10× overall and 1.50× worst. Heapsort was closest at 1.17×.
Particles had the largest gap at 3.10×. Start by profiling the trusted
launcher, package checks and worker startup. The same six ANVL binaries
took 311–342 ms on small inputs (three timed launches each). Their median
size was 17.9 MiB, about 7.5× Go's. Preserve validation and isolation when
testing a smaller launcher.

Five separate profiled ANVL runs per kernel after warm-up measured medians
of 547, 417, 271, 423, 471 and 208 ms inside the worker, in table order.
These samples use freshly built workers. The differences from standalone
times are estimates and include run-to-run variation. Recheck particles
and matrix multiplication with equivalent in-process controls before
attributing the remaining gaps to arithmetic, bounds checks or code generation.
Whole-process memory for the parent and worker together remains unmeasured.

**Dev runtime limits.** Cranelift passed all six small kernels. At full size
fib and collatz matched. Sieve, matmul and heapsort exceeded its stack
storage budget. Particles exceeded a 40 s diagnostic timeout. No full dev
geometric mean is available. Investigate array copies in Cranelift before
attempting a dev comparison with Go.

### Generated programs

Times in ms. The 1,000-function dev columns show medians of five passes
with rotating order. Edit + run sums each rebuild and the following launch
through exit, then takes the median. The 10,000-function columns show one
pass. Each clean build used a fresh work folder with global caches available.
Every initial and edited answer matched. A first pass under severe CPU
contention is retained separately in the JSON. The reported passes checked
load before each build. Some still encountered contention during compilation.

| Dev toolchain | 1k clean | 1k edit | 1k edit + run | 10k clean | 10k edit | 10k edit + run |
|---|---:|---:|---:|---:|---:|---:|
| ANVL | 575 | 490 | 1463 | 3439 | 3405 | 6651 |
| C | 352 | 342 | 430 | 2320 | 1965 | 2395 |
| Go | 698 | 661 | 891 | 2541 | 2337 | 2750 |
| Rust | 1040 | 865 | 968 | 9008 | 5621 | 6234 |
| Zig | 2981 | 3213 | 3249 | 6929 | 6762 | 6793 |

ANVL's 1k edits ranged from 439 to 1,400 ms. Even the fastest missed
300 ms and took 1.30 s with execution. The median clean build beat Go
and trailed C at 1k. Both were faster at 10k. The observed 6.0× increase
in clean build time needs repeated 10k samples before assessing scaling.
The similar clean and edit times make reuse of unchanged work worth
profiling. Separately, the median edited 1k launch took 973 ms.

In a single 1k release pass, ANVL built in 2.93 s, Rust in 6.00 s
(4.52 s checked), Clang in 0.51 s (0.60 s trapping overflow), Go in
0.82 s and Zig in 11.41 s (15.46 s ReleaseSafe). Repeat before claiming
a release build advantage.

## Why these languages

- **C (clang)** uses LLVM at `-O3`. The checked build traps integer overflow
  and still relies on the source for array bounds.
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

For compact builds, run `python ../../../tools/build_compact.py` first.
Use the printed path as `--anvl`. Add `--native-arm64` to the helper to
include the same optional cross-compiler used for the Windows runs.
To compare packaging with one compiler, use

```
python bench.py --anvl ../../../target/release/anvl.exe --require-all run --size full --warmup 1 --repeat 9 --baseline rust-release-checked --toolchains anvl-compact,anvl-release,rust-release-checked,rust-release,c-release-checked,c-release,zig-release-safe,zig-release-fast,go-release
python bench.py --anvl ../../../target/release/anvl.exe --require-all compile --functions 1000 --toolchains anvl-compact,anvl-release
```

For the original configurations, use

```
python bench.py --anvl ../../../target/release/anvl.exe --require-all run --size full --warmup 1 --repeat 8 --baseline rust-release-checked
python bench.py run --size medium --toolchains python,anvl-interp --baseline python
python bench.py run --size small --toolchains rust-release,anvl-interp  # smoke test
python bench.py --anvl ../../../target/release/anvl.exe --require-all compile --functions 1000 --toolchains anvl-dev,c-dev,go-dev,rust-dev,zig-debug,anvl-release,c-release,c-release-checked,go-release,rust-release,rust-release-checked,zig-release-fast,zig-release-safe
python bench.py --anvl ../../../target/release/anvl.exe --require-all compile --functions 10000 --toolchains c-dev,rust-dev,zig-debug,go-dev,anvl-dev
python bench.py compile --functions 10 --toolchains anvl-interp
```

`run` checks each warm-up and measured answer. The JSON keeps individual
wall times and arguments. Ratios use the median for each kernel and require
all selected kernels to pass. `--require-all` also rejects missing selections
before timing. Use a fresh work folder, AC power and an idle machine.

Run times cover launch through exit. The console and JSON label each execution
class. Generic `--baseline` ratios stay within isolated ANVL native packages,
ordinary external native programs or interpreters. Rattle remains excluded.
A shared class does not guarantee equal semantics. For matched isolation,
give every peer the same restrictions and worker lifecycle. For compute
alone, measure the same kernel boundaries inside each process.

The console and saved JSON `progress` compare each requested `anvl-release`
and `anvl-compact` separately to `rust-release-checked`, regardless of
`--baseline`. This goal compares end-to-end deployment of the tested packages
only. ANVL isolates its worker and Rust runs directly. Use all six full
workloads above. Replace CLI with the path printed by the compact build.

```text
python -B bench.py --anvl CLI --require-all run --size full --warmup 1 --repeat 9 --toolchains anvl-release,anvl-compact,rust-release-checked
```

`within` requires both a geometric mean ≤1.10× and a worst ratio ≤1.50×;
`above` misses at least one. Smaller inputs, subsets, missing comparisons,
failed answers or incomplete samples give `incomplete` with a reason, never
a full score. A selected-subset mean is diagnostic only. The separate
`time_targets` are 10× planning budgets against the fastest successful
peer measured per kernel or build phase. Timing targets never decide exit status.

`anvl-release` includes source admission, package checks, worker staging
and sandbox startup on each launch. `anvl-compact` moves source admission
into the build. Both sizes include the trusted parent. The memory column samples the
parent process only and cannot establish total worker memory. To isolate
ANVL's kernel, set `ANVL_PROFILE_COMPILE=1` and run the generated source with
`anvl run FILE --native --llvm --native-opt speed ARGS`. Keep these internal
times separate from the cross-language process comparison.

`compile` generates N small functions (at least two) in each language,
times a clean build, changes one constant in the middle function, times the
rebuild, and checks both answers. Choose a different `--functions` count if
the edit would leave the answer unchanged. Clean builds start with a fresh
local work folder. Global compiler and dependency caches can be warm. Each
ANVL build uses a fresh executable name so rebuilds preserve the previous
artifact and never overwrite it.

Both commands exit unsuccessfully when no benchmarks run or any measured
case fails. Missing toolchains are listed as skipped. Check the toolchain
names in the output before comparing results.

Results are saved as JSON in `results/`. Generated sources and binaries go in
`work/`, or wherever `--work` points.

Set `ANVL_PROFILE_COMPILE=1` to print elapsed milliseconds for parsing (including
lexing), resolution, type checking, semantic graph construction, elaboration,
SSA lowering and verification, metadata, and admission to stderr. The normal
check/run result stays on stdout. Per-stage times exclude source IO and cleanup;
whole-process measurements include them.
The native build also reports Cranelift or LLVM IR, native object, SDK verification,
staging, link and packaging stages. Launch a development package with
`ANVL_PROFILE_COMPILE=1` to additionally report embedded admission, bundle
execution, native child and kernel duration. Bundle, child and kernel are
nested intervals. Keep these profiling runs separate from matched latency samples.
The CLI's ordinary resource profile admits 16,384 declarations. The original
4,096-declaration profile remains available as `CompilationLimits::restricted_programs()`.
Use `python bench.py --anvl <binary> compile --scaling-check` for the 1k/10k
frontend wall-time and peak-memory report (median of five). Per Decision 0054's
2026-10-23 amendment, component stages gate instruction-count growth at 10.5;
component wall time is reported without a gate. The 10.5 wall-time gate applies
to the whole clean native build, including checking, lowering, code generation,
object writing and linking.

### Worktree benchmark

Run from the repository root with Python 3.11+ and Git with orphan worktree
support. Use the freshly built CLI for your platform. Each command emits JSONL.

```text
python -I -B examples/basics/bench/worktrees.py --tool cargo --smoke
python -I -B examples/basics/bench/worktrees.py --tool anvl --anvl target/release/anvl.exe --smoke
python -I -B examples/basics/bench/worktrees.py --tool forge --forge /absolute/path/to/forge --smoke
```

Smoke uses 32 helpers once. Omit it for `--functions 1000 --repeat 3`.
Each round seeds one disposable Git worktree, builds the same source in
another, retries untouched, then edits one helper. After priming all four
with the original, it builds four different edits together. A new group
builds the original concurrently with empty targets and a fresh store.
Setup and session spawning are separate. Batch wall time ends after all
answers pass; worker build and run times overlap. ANVL run time includes
package verification. The numbers alone never establish a cache hit.

Rust uses dependency-free checked dev builds, offline with one Cargo job
per worktree. Only [0xtlt/Forge](https://github.com/0xtlt/forge) shares a
temporary store within a group. Supply a trusted installation with a backend
for the repository Rust pin adjacent to `bin/` or via `FORGE_BACKEND`.
The driver requests strict no-LLVM-fallback mode. ANVL uses one native dev
session per worktree with its normal internal parallelism. Job budgets and
generated programs differ; compare within each tool before comparing tools.

#### Worktree scaling

`--scale N` replaces the default sequence. Choose 1, 2, 4, 8 or 16 workers
per invocation and more helpers than workers. Each round concurrently
builds the original in N empty worktrees, then edits a different helper
in each and builds again in the same group. These are generated programs,
not compiler self-builds. This PowerShell sweep runs each width separately.

```powershell
foreach ($n in 1,2,4,8,16) {
    python -I -B examples/basics/bench/worktrees.py --tool cargo --scale $n --resources
    if ($LASTEXITCODE) { break }
    python -I -B examples/basics/bench/worktrees.py --tool anvl --anvl target/release/anvl.exe --scale $n --resources
    if ($LASTEXITCODE) { break }
}
```

Batch throughput is verified builds per minute of overlapping wall time
from worker release through the last checked answer. Source preparation
is excluded. Compare worst worker latency, per-worker build, run and
checked times, and output bytes. A failed batch earns no rate. Smoke
checks the harness, not sustained throughput.

Optional `--resources` samples runner descendants with psutil about every
20 ms. CPU seconds exclude previous resident time. Peak bytes are the
largest simultaneous RSS sum, not a sum of individual peaks. Sampling
adds overhead, can miss short processes and double-count shared pages.
Missing psutil or no usable sample yields `unavailable`.

### Paired edit benchmark

Build the CLI from the repository root in the configured native toolchain
environment, then run one of these commands from `examples/basics/bench`.

```text
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
```

Windows:

```powershell
python -B bench.py --anvl ../../../target/release/anvl.exe --require-all --timeout 120 compile --functions 1000 --repeat 3 --toolchains anvl-dev,go-dev,rust-dev
```

Unix:

```sh
python3 -B bench.py --anvl ../../../target/release/anvl --require-all --timeout 120 compile --functions 1000 --repeat 3 --toolchains anvl-dev,go-dev,rust-dev
```

Each round rotates the first toolchain. Each pair starts in a fresh folder
with global caches available. It keeps the same source path and stamp for
the local edit. Function 500 changes its multiplier from 31 to 37 while
the caller stays fixed. The two runs must return 496563360 and 496201327.

The JSON records `repeat` (default 1) and each toolchain's `samples` with
`trial`, `position`, `ok` and `detail`. For each pair, `edit_to_result_s` adds
`rebuild_s` to `post_edit_run_s`, the first verified launch through exit.
It excludes `clean_build_s`, the clean run and harness work between processes.
Take the median **after pairing**. Adding the two column medians can give a
different answer. A failed clean phase skips that edit. Any failed pair
retains its details, invalidates the toolchain's medians and fails the command.
Interpreter checks use `clean_check_s` and `recheck_s` without executable totals.
Use `run` for repeated kernel timings. Its peaks cover the parent process only.

For 1,000 functions, `progress` compares the verified `anvl-dev` rebuild and
paired edit-to-result medians with 0.300 s and 1.000 s respectively.

The session driver compares one-shot, fresh, reused and recomputed check/test
decisions, including edits with preserved timestamps and failure/repair controls.
From the repository root on Unix (on Windows, pass the absolute CLI `.exe` path):

```sh
python3 -I -B examples/basics/bench/session.py --anvl "$(realpath "${CARGO_TARGET_DIR:-target}/release/anvl")" --smoke
```

Omit `--smoke` for repeated edit cycles. Inspect the JSON outcomes and counts
before comparing latency. Reused test verdicts must be reported as reuse.

Add `--build` for paired development builds and verified executable launches,
using the existing SDK and supported host. Run from the repository root on Unix.

```sh
python3 -I -B examples/basics/bench/session.py --anvl "$(realpath "${CARGO_TARGET_DIR:-target}/release/anvl")" --smoke --build
```

The driver requires a fresh caller-owned output for each build. It verifies
the new package against the CLI and source, moves it to an unused name and
launches its existing isolated parent. Compare build and launch times separately
and combine them only within each verified pair. The collision and type-error
controls must fail without changing an occupied output or running a stale file.
Omit `--smoke` for repeated edits.

Keep the `edit` pairs and `same` pairs separate in the build report.
Edits alternate changed source bytes. The `same` step repeats the edited
source byte-for-byte after successful builds and compares one-shot, resident
and verify arms. Only exact-source builds can skip the complete front end.
Check `frontend_reused`, its body and SSA counts, and the separate codegen
counts. The verify arm recomputes and compares hits and the `fresh` bypass
must rebuild with empty resident state. Both controls retain independent
answers and package checks. Measure each pair through fresh linking, packaging
and supervised launch. Report unchanged-source latency separately from edits.

Before whole-front-end snapshot reuse, F419 Windows profiled the same
generated 1,000-function edit in two order blocks with the development
codegen session. The table reports median
Cranelift-stage milliseconds and user-body counts per session request.
Every one-shot build compiles all 1001 user bodies.

| Step | One-shot ms | Session ms | Session reused / compiled |
|---|---:|---:|---:|
| Cold | 45.37 | 46.28 | 0 / 1001 |
| Edited | 40.19 | 32.04 | 805 / 196 |
| Restored | 44.95 | 36.04 | 805 / 196 |
| Unchanged | 35.71 | 2.62 | 1001 / 0 |

The successful packages matched and both wrong-type controls rejected.
The maximum session-process peak RSS was 160.3 MiB, and the maximum
sampled private memory was 231.1 MiB. These are total process figures.
Incremental cache memory needs a separate baseline.

The separate unprofiled paired run completed on Windows. Values are median
ms in one-shot / session order, including the first verified package launch.

| Step | Build | Launch | Paired total | Session faster total |
|---|---:|---:|---:|---:|
| Cold | 576.09 / 542.84 | 1348.18 / 3688.11 | 1924.28 / 4230.94 | 0/2 |
| Edited | 2462.37 / 507.88 | 838.03 / 855.50 | 3557.29 / 1387.53 | 4/6 |

Both cold session totals were slower. The two slower edit-session totals
were 4189.55 versus 3951.56 ms and 2632.09 versus 2413.87 ms. The session
records fewer body compilations. SDK verification, linking, packaging and launch
remain fresh. Windows stalls leave attribution of end-to-end latency
inconclusive. Keep phase measurements and complete paired totals separate.

For a direct native run against fresh build plus launch, use the opt-in
`--direct` comparison from the repository root. Run it twice for two blocks.

```sh
python3 -I -B examples/basics/bench/session.py --anvl "$(realpath "${CARGO_TARGET_DIR:-target}/release/anvl")" --direct
```

Use the absolute matching CLI `.exe` on Windows. This sets `CI=1` for the
Cranelift verifier in both arms and checks every answer and wrong-type refusal.
The direct run returns the answer through the normal supervised parent without
delivering a package. The package arm includes building and its first launch.

F419 Windows medians in ms over two blocks with the same CLI and inputs.
All 12 valid pairs and both wrong-type rejection pairs matched independently.

| Workload | Direct run | Build + launch | Pairs faster direct |
|---|---:|---:|---:|
| Generated 1,000 functions | 739.44 | 2709.0 | 7/8 |
| Quickstart | 443.39 | 2210.4 | 4/4 |

One generated direct run took 3,893 ms against a 1,431 ms matched build plus
launch. Package timings varied substantially too. Packaged launches recheck
embedded source, and process creation varies across both routes. The bounded
edit-to-answer measurements include these costs. Profile stages to attribute them.

The table above covers the pilot before codegen reuse. On the final Windows
CLI, median direct vs build-plus-launch times were 1,852.79 vs 2,065.29 ms
for the generated program (direct faster in 2/4 pairs, two direct runs over
3 seconds) and 661.64 vs 850.26 ms for quickstart (1/2). Windows latency
was unstable and the large pilot advantage did not repeat.

F422 compared eight matched pairs per platform across two blocks with
1,000 generated helpers and `CI=1`. Median direct run vs one-shot build
plus launch was 925 vs 1,936 ms on Windows (direct faster in 8/8) and
377 vs 886 ms on Ubuntu WSL2 (7/8). On each platform 7/8 direct runs
finished under one second. Direct runs retain SDK checks and supervision
but deliver no package.

This was not a resident rebuild speedup. In the separate `--build` trial,
stable slots cut recompiled user bodies from 196 to 2, but median edit
build time rose from 625 to 760 ms on Windows and 451 to 557 ms on Ubuntu
WSL2 (six edits per version and platform).

#### Windows x64, December 16, 2026

[Three pairs per toolchain](results/2026-12-16_edit-windows-x64.json), all
answers verified. Medians in seconds on Windows 11, Core Ultra 9 185H,
Python 3.13.17. ANVL CLI SHA-256
`6e447ece39c71dda081f372433fd57bc144c7d95fd921ca3c229c1ebd9f4db8b`.

| Development profile | Clean build | Rebuild | First edited run | Edit to result |
|---|---:|---:|---:|---:|
| ANVL Cranelift, no optimization | 0.511 | 0.471 | 0.795 | 1.260 |
| Go 1.27.2, `-N -l` | 0.636 | 0.625 | 0.212 | 0.830 |
| Rust 1.99.0, incremental, opt-level 0, debug info | 0.822 | 0.652 | 0.099 | 0.751 |

These three repeats are diagnostic only. CPU load sampled before and after
was 0% and 68%. First clean builds took 2.185 s for ANVL and 5.356 s for Go.

#### Compare Cranelift packages on Linux

From the repository root on Linux x64 with the pinned SDK and Go on `PATH`,
prepare the CLI once and run six paired edits. Launcher preparation is
outside the measured builds.

```sh
cli=$(CI=1 python3 -B tools/build_compact.py) &&
CI=1 python3 -B examples/basics/bench/bench.py --anvl "$cli" --require-all --timeout 120 \
  compile --functions 1000 --repeat 6 --toolchains anvl-dev,anvl-cranelift-compact,go-dev
```

Both Cranelift profiles disable optimization. `anvl-dev` keeps debug lines
and rechecks source at launch. The opt-in `anvl-cranelift-compact` adds
`--release` to check source at build time, use a different link path and
omit debug lines. Each launch verifies the package, checks inputs, starts
a fresh isolated worker and validates its result. `anvl-compact` uses
optimized LLVM.

To build the Cranelift compact package yourself, use the same CLI and a
fresh output name.

```sh
CI=1 "$cli" build examples/quickstart.anvl --native --native-opt none --release -o quickstart-compact
```

## Toolchains (bench.json)

| Language | Release | Release with checks | Dev |
|---|---|---|---|
| C | `c-release` (`-O3`) | `c-release-checked` (overflow traps) | `c-dev` (`-O0 -g`) |
| Rust | `rust-release` | `rust-release-checked` | `rust-dev` (incremental) |
| Zig | `zig-release-fast` | `zig-release-safe` | `zig-debug` |
| Go | `go-release` | (Go never checks overflow) | `go-dev` (optimizations off) |
| Python | `python` (no build step) | | |
| ANVL | | `anvl-release` (LLVM speed), `anvl-compact` (same backend with `--release`) | `anvl-dev` (Cranelift none), `anvl-interp` |

### Optional Blood release comparator

Use a locally installed [Blood v0.0.19](https://github.com/anomalyco/blood/releases/tag/v0.0.19)
compiler on Linux x86-64 with its build tools already available. From this folder:

```sh
python3 -B bench.py --blood /absolute/path/to/blood --require-all run --size full --warmup 1 --repeat 3 --baseline rust-release-checked --toolchains blood-release,rust-release-checked,go-release
```

The opt-in `blood-release` toolchain builds offline in a fresh project using
the local toolchain, records compiler version/SHA-256 and checks every answer.
It supports `run` only. Ratios require an explicit ordinary-native peer baseline.
Blood is excluded from the six-kernel goal ratios and planning time budgets.
Report same-host launch-to-exit times and differences in arithmetic and containment.

### Experimental Rattle comparator

Run the offline Fibonacci command below first, then the two-function edit
with fallback disabled. [Eklund’s external module](../../../research/feature-comparison-and-prospects-2026.md#rattle-benchmarks-2026-12-21)
failed before proof because `bazel/hash_library.sh` was missing. We have
not reproduced that failure. Record setup errors, unsupported input and
proof rejection separately, with the first diagnostic.

`rattle-proved` is opt-in and has not been run here. On x86-64 Linux use a
trusted, offline environment with Bazel 9.3.1 already installed as `bazel`,
cached dependencies and a prepared [Rattle module](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md)
containing `build/rattle`. Choose a dedicated executable work directory
outside that checkout. From this benchmark directory run

```bash
export RATTLE_ROOT=/absolute/path/to/rattle/rattle
work=/absolute/path/to/bench-work
python3 -B bench.py --work "$work" --require-all run --size small --kernels fib --toolchains rattle-proved --repeat 3
python3 -B bench.py --work "$work" --require-all compile --functions 2 --toolchains rattle-proved --repeat 3
```

The first command creates an [external module](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/outside/MODULE.bazel)
at `$work/rattle-proved`. Keep that path fixed because it determines
[Bazel's output base](https://bazel.build/remote/output-directories).
Use a new work directory for a different Rattle checkout.
If dependencies are missing, the offline build fails. Only in a trusted
setup where [fetching is permitted](https://bazel.build/external/overview#fetch-a-repository),
prepare that module separately with the same pinned Bazel and user account

```bash
(cd "$work/rattle-proved" && bazel --batch --ignore_all_rc_files fetch //...)
```

Retry the benchmark offline with the same `--work`. Each kernel or edit
pair gets a fresh package. Both builds in a pair use the same `src/main.rs` path.
The Rust templates
and generator are unchanged. Build time includes batch Bazel startup and
the proof-enabled `program` target with fallback disabled. Cached work can
still count. `--nofetch` requires local dependencies and is not a sandbox.
Do not use a launcher that downloads Bazel.

A failed build never launches an old binary. Every run must independently
return the expected answer, here 6765 for Fibonacci and 30784 then 52060
for the edit. A proof does not establish those numbers. Unsupported Rust
features or missing dependencies are failures with `--require-all`.
Keep [proof-free edit feedback](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/REFERENCE.md)
separate. Rattle contributes neither ratios nor speed targets pending parity.

### Optional Zerolang byte search

From this directory on Linux x64, use a freshly built native-capable CLI,
an empty work directory and, optionally, the [ten public cases](https://github.com/vercel-labs/zerolang/blob/523dc7471ff62e69ec4bed3e393d6028bac86627/catalog/core/find_byte@0.0.0/tests/public.json)
from a local checkout. Omit the `--public` argument to run just the independent
holdouts. The public file's SHA-256 is
`e155728281f6622e5896599d87b611a7e4d495b47945ae8997bd266b9af2ec2d`.

```bash
set -e
ANVL=/absolute/path/to/anvl
work=/absolute/path/to/empty-work
ZERO=/absolute/path/to/zerolang
"$ANVL" build find_byte.anvl --native --native-opt none -o "$work/find_byte"
python3 -B zerolang.py --anvl-exe "$work/find_byte" --public "$ZERO/catalog/core/find_byte@0.0.0/tests/public.json" --repeat 5
```

After `--` pass one text argument. Encode offset, length, needle and every
byte of the whole buffer in order, one `chr(256 + n)` per value. Before
searching, ANVL checks the three header scalars (offset and length 0–4096,
needle 0–255), decodes up to 4,096 bytes and validates the window against
the decoded size. Expect one decimal result with LF, exit 0 and empty
stderr. Only the harness uses 4097 for malformed data or an invalid window.
Times include ANVL launch, transport and exit. This [contract check](../../../research/feature-comparison-and-prospects-2026.md#zerolang-byte-search)
runs no Zero code and contributes no ratios to the six kernels.

### Optional Jolt comparison

Run from the repository root with Python 3.11+ and a trusted, self-hosted
[Jolt v0.3.0](https://github.com/isthisben/jolt/tree/v0.3.0) on Apple Silicon macOS.

```sh
python3 -I -B examples/basics/bench/jolt.py --jolt /absolute/path/to/jolt --size full --repeat 11
```

The [recursive Fibonacci program](kernels/fib/fib.jt) takes its input at run
time. Use the same cases as [ANVL](kernels/fib/fib.anvl). Small, medium and
full use 20, 30 and 40 and must print 6765, 832040 and 102334155 respectively.
The command builds once, measures the first launch and 11 repeats, then
checks another input outside the timer to catch constant answers. Rerun
the command for fresh builds. Each launch includes execution through exit.
The driver hashes the new image before launch, so the first timing excludes
that read. It does not measure a cold filesystem. Retain each JSON line
including hashes, environment, executable bytes and raw times. Exit 2 means
unavailable or invalid arguments. Exit 1 means a failed measurement.
Exclude Jolt from the fixed six ratios. Its [upstream three-kernel workload](../../../research/feature-comparison-and-prospects-2026.md#jolt-build-and-launch-costs)
and safety guarantees differ. No Windows or Linux comparison counts as a
matched Apple Silicon result.

For ANVL use the [paired edit benchmark](#paired-edit-benchmark) and measure
through the checked answer. Separate direct runs from packaged execution.
Record SDK checks, link, packaging, process creation and time to exit.
Subtract launcher overlap once per direct run. A session hit also saves
frontend and code generation work. Never attribute the whole difference
to the linker or count failed launches as fast results.

### Goose loop comparison

Goose is a proposed research comparator outside the fixed six and their
ratios. Use its [loop study](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/bench/spmd/README.md)
to design a one-core trial. Match inputs, layout, arithmetic and outputs.

- Start with the independent `i64` updates within one [particle step](kernels/particles/particles.anvl).
  Preserve seed, step and checksum order. Then try independent [matrix cells](kernels/matmul/matmul.anvl)
  with checked dot products and the final sum in scalar order. Reserve
  Mandelbrot as a holdout for branches that diverge across lanes.
- Check independent answers, empty inputs, tails shorter than a vector and competing
  panics. Require the same first fault and prior writes. Overlapping writes
  must block vectorization. Use scalar execution whenever proof fails.
- Compare plain loops (the compiler may vectorize), forced scalar and
  explicit SIMD. Record compiler flags, CPU and the lowering report. Check
  generated instructions and which path ran, including scalar fallback.
  Measure multicore separately. Report paired compute and launch-to-exit
  times, build time and shipped bytes. Defer if gains vanish end to end.

### Tracing array updates

Follow a hot update from ownership checks through lowering to machine code.
Check for copies into call arguments and back out on return. Try an in-place
update only when aliases, snapshots and first faults remain correct. Report
logical copy sizes separately from measured memory traffic. Track build time
and compiler memory too, especially if scalar replacement of aggregates
(SROA) splits large copies into many operations.

After removing avoidable copies, check data layout and cache-line locality,
then branch prediction and instruction scheduling. Try prefetching or SIMD
only for a remaining measured bottleneck. The [post](https://x.com/BetterSoftwareC/status/2135415914245886112)
and [conference talk](https://youtu.be/xfijboWDHqc) are research leads.

Compare matched builds in both orders on the same machine. Keep inputs,
isolation, budgets, receipts and output checks fixed. Repeat on held-out
inputs, including failures. Separate worker time from end-to-end time.
Report cycles, instructions, cache misses and branch misses per completed
row or group for the same interval. Mark unavailable counters explicitly.

## Rules for the kernels

- Same algorithm and data layout in every language; no parallelism, unsafe code
  or SIMD intrinsics.
- No arithmetic overflow, so checked and unchecked builds give the same answer.
- ANVL and Go read dimensions from arguments. ANVL keeps fixed capacities
  in the generated source. Rust uses `black_box`, C and Zig use volatile reads.
- Check each expected answer independently with `python reference.py`.
  The particle model unfolds each reflection into straight-line motion.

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

## Native compilation speed, October 25, 2026

The before compiler is `85b662cc`. Measurements use the Ultra 9 185H laptop,
pinned release builds, `bench.py`'s generated 1,000/10,000-function programs,
Cranelift `speed`, full allocation recording and fresh objects/executables.
There is no ANVL code or SDK-verification cache. ANVL throughput tables are
medians of seven warm, interleaved samples; timing workloads ran separately
from validation.
Whole clean build time includes compiler startup, checking, lowering, code
generation, object writing and linking, ending before child execution.
Peak memory is the compiler process's peak working set/RSS, not the sum of
compiler and linker/guest memory.

The scheduling fix starts the largest body early and collects independent
codegen results without the checker's bounded, ordered result channels.
It restores definition order before emitting an object or selecting an error.
One-worker and small-program compilation stay serial. Checker, semantic,
elaboration and SSA scheduling and their budget behavior are unchanged.
Parallel backend errors wait for admitted bodies to finish; this can do more
work on a backend-rejected module, bounded by its admitted function set and
selected worker count.
The regression injects distinct errors in an earlier definition and the
largest body and checks the earlier error at 1/2/3/7/22 workers. Existing
object tests compare complete serial/parallel COFF and ELF bytes.

### Production before/after

Times are milliseconds; memory is MiB. Windows:

| Functions | Workers | Whole before | Whole after | Cranelift before | Cranelift after | Peak before | Peak after |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 1 | 526.704 | 514.329 | 106.203 | 102.944 | 62.6 | 62.6 |
| 1,000 | 22 | 371.226 | 360.174 | 33.311 | 22.294 | 81.9 | 79.2 |
| 10,000 | 1 | 3,918.112 | 3,982.453 | 1,143.224 | 1,145.574 | 309.4 | 312.1 |
| 10,000 | 22 | 2,328.920 | 2,202.740 | 396.904 | 303.607 | 340.2 | 351.7 |

Ubuntu 24.04/WSL on the same laptop:

| Functions | Workers | Whole before | Whole after | Cranelift before | Cranelift after | Peak before | Peak after |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 1 | 370.452 | 381.569 | 113.282 | 116.479 | 77.5 | 77.6 |
| 1,000 | 22 | 266.139 | 257.489 | 39.213 | 30.431 | 135.2 | 124.1 |
| 10,000 | 1 | 3,834.574 | 3,833.640 | 1,201.706 | 1,214.221 | 317.6 | 317.7 |
| 10,000 | 22 | 2,566.142 | 2,399.824 | 432.643 | 333.382 | 359.2 | 370.2 |

After-only object/link/execution breakdown, milliseconds. Kernel time runs
between the runtime's admitted boundary and terminal outcome; child wall also
includes process startup and containment, excluding fallback cleanup:

| OS | Functions | Workers | Object | Link | Kernel | Child wall |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Windows | 1,000 | 1 | 0.978 | 56.095 | 0.243 | 164.402 |
| Windows | 1,000 | 22 | 1.265 | 57.581 | 0.181 | 164.273 |
| Windows | 10,000 | 1 | 9.595 | 65.737 | 1.825 | 181.314 |
| Windows | 10,000 | 22 | 11.315 | 65.851 | 1.918 | 168.752 |
| Ubuntu | 1,000 | 1 | 0.974 | 11.468 | 0.039 | 2.918 |
| Ubuntu | 1,000 | 22 | 1.061 | 16.972 | 0.035 | 2.735 |
| Ubuntu | 10,000 | 1 | 10.552 | 16.428 | 0.479 | 3.379 |
| Ubuntu | 10,000 | 22 | 12.136 | 22.003 | 0.451 | 3.200 |

At 10k, Windows Cranelift scaling improves from 2.88x to 3.77x; Ubuntu from
2.78x to 3.64x. The 10k/1k whole-build ratios after the fix are 7.74/6.12
on Windows and 10.05/9.32 on Ubuntu, for 1/22 workers respectively: all pass
the 10.5 wall-time gate. Peak memory rises about 11 MiB at 10k with 22 workers.
Single-worker Cranelift time is essentially unchanged;
whole-build single-worker samples vary in both directions.

Fresh single-worker Callgrind component counts remain within the 10.5
instruction-growth gate for the 10.17x larger source:

| Component | 1k instructions | 10k instructions | Ratio |
| --- | ---: | ---: | ---: |
| Shared lowering + verifier | 57,200,917 | 570,973,357 | 9.982 |
| Cranelift | 1,052,115,700 | 10,848,369,741 | 10.311 |
| Object writing | 12,634,609 | 116,292,879 | 9.204 |

The parallel scheduler adds one atomic dispatch per job and linear collection
passes; it does not walk a definition's IR repeatedly.

### Full-hash SDK follow-up

The second fix hashes independent link inputs concurrently, limited by the
selected worker count and the nine input files. Every file is still read and
SHA-256 authenticated on every build. The single-worker path, build-script
verification and conformance-driver verification remain serial. Failures are
selected in the original linker-first/library order. The regression changes
bytes without changing size/mtime and checks failure precedence at
1/2/3/7/22 workers; there is no metadata cache.

Seven paired production medians comparing the codegen fix with this follow-up:

| OS | Functions | Workers | Whole before, ms | Whole after, ms | SDK after, ms | Peak after, MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Windows | 1,000 | 1 | 541.774 | 547.553 | 118.467 | 62.6 |
| Windows | 1,000 | 22 | 369.048 | 334.686 | 82.682 | 79.6 |
| Windows | 10,000 | 1 | 3,991.745 | 4,047.280 | 119.658 | 310.4 |
| Windows | 10,000 | 22 | 2,205.462 | 2,137.400 | 83.170 | 350.4 |
| Ubuntu | 1,000 | 1 | 374.491 | 378.366 | 14.424 | 77.4 |
| Ubuntu | 1,000 | 22 | 245.900 | 241.116 | 6.805 | 125.9 |
| Ubuntu | 10,000 | 1 | 3,848.202 | 3,833.384 | 14.394 | 317.6 |
| Ubuntu | 10,000 | 22 | 2,376.019 | 2,375.395 | 7.888 | 372.0 |

An isolated Windows paired SDK-only run measured 112.845 -> 82.163 ms for
serial/parallel full verification. The largest single file remains serial
SHA-256 work; changing that digest rule or accepting metadata instead of bytes
is not part of this fix. Final whole-build 10k/1k ratios are 7.39/6.39 on
Windows and 10.13/9.85 on Ubuntu, at 1/22 workers: all pass 10.5.

The existing `ANVL_PROFILE_COMPILE=1` output now explicitly reports SDK
verification, staging, input admission, line-table preparation and release of
frontend inputs. Alongside the original stages, their per-sample residual is
0.993/3.710 ms at 1k/10k on Windows, and 0.888/2.969 ms on Ubuntu. The SDK cost
has been reduced, and it is no longer hidden outside the stage report.
Those residuals are inside the compiler's timer. The external Windows clean
build measurements include about another 12 ms before/around that timer
(compiler process startup and parent-side timing/pipe scheduling).

| Windows whole clean build | 1k, seconds | 10k, seconds |
| --- | ---: | ---: |
| ANVL, 22 workers, after both fixes | 0.335 | 2.137 |
| Owner's c-dev reference | 0.327 | 1.385 |
| Owner's go-dev reference | 0.625 | 1.767 |
| c-dev, remeasured in this batch | 0.349 | 1.476 |
| go-dev, remeasured in this batch | 0.652 | 1.873 |

The fresh C/Go measurements use the same pinned clang 23.1.3 and Go 1.27.2,
`-O0 -g` and `-gcflags=all=-N -l`, fresh source/package builds and warm standard
library caches, with seven warm builds measured consecutively per variant.
ANVL meets the contemporary 1k C/Go medians but is still 8 ms behind the
owner's recorded c-dev reference. At 10k it remains behind both toolchains
under either baseline. The full absolute performance target is not yet met.

### The missing build time

Initial diagnostic binaries timed SDK verification, staging, entry admission,
line-table preparation and release of frontend inputs, plus individual bodies
and merges. The extra per-body timers were not retained. Basic missing-stage
timers are now in the existing production profiling output, as described in
the SDK follow-up. Use the production tables above for throughput comparisons.

| Previously unreported work, 22 workers | 1k, ms | 10k, ms |
| --- | ---: | ---: |
| Gap before adding diagnostic timers | 127.849 | 174.150 |
| SDK admission and full link-input SHA-256 checks | 121.356 | 124.280 |
| Object/runtime/launcher staging | 2.450 | 3.707 |
| Entry-argument admission | 0.038 | 0.198 |
| Native line-table preparation | 0.743 | 9.245 |
| Releasing frontend inputs | 2.405 | 34.604 |
| Remaining gap | 1.022 | 3.999 |

Gap/residual are computed per sample before taking their medians; medians of
different rows need not add exactly. Launcher writing is included in staging
(1.024/0.867 ms), not an additional cost. The old `native link` timer measured
only the rust-lld subprocess. `check_link_inputs` runs first and authenticates
167.4 MiB on Windows: the 116.9 MiB linker and eight libraries totaling
50.4 MiB. An isolated harness using the release SDK-checking code measured
117.406 ms for the full set and 0.119 ms for file identity/size/mtime checks.

**Proposed SDK verification cache; not accepted or implemented.** Key a
per-machine stamp by target/SDK schema, expected SHA-256, resolved path,
volume/device plus file identity, size and high-resolution modification time.
Full-hash misses, changed/unsupported identities and metadata/read errors;
full-hash differential, test and qualification runs. For ordinary dev builds,
propose a full rehash after ten minutes or 128 hits, whichever comes first.
That interval is a proposed policy choice. All caches remain paused under the
owner's replacement October 25 plan. The measured metadata-hit cost
excludes persistent-cache serialization and access-control checks.

This is not equivalent to authenticating bytes on every build. A controlled
same-file rewrite with restored mtime preserved every proposed metadata key
field while changing SHA-256. Periodic hashing bounds the stale-acceptance
window; it does not remove it. Owner approval must define the SDK immutability
and trust assumption. A hit might save roughly 117 ms against the serial
baseline, or about 83 ms after parallel full verification; it would not by
itself close the 10k whole-build gap. Production still fully rehashes all pins
on every link. No generated-code cache has been started.

### Windows child startup

An isolated instrumented copy of the pinned launcher used the production
runtime, minimal environment, `CREATE_NO_WINDOW`, fresh AppContainer profiles,
the same job restrictions and a scalar entry. Fresh-file medians of seven:

| Work | ms |
| --- | ---: |
| Write launcher / scalar executable | 1.544 / 1.344 |
| Parent launch through launcher `wmain` | 64.150 |
| Launcher initialization and control socket | 1.436 |
| Job limits | 0.031 |
| Create AppContainer profile | 16.352 |
| File/directory ACLs | 0.727 |
| Pipes, inherited handles and attributes | 0.075 |
| Create suspended guest process | 36.815 |
| Assign job, resume and start relay | 0.094 |
| Guest startup through boundary admission | 15.766 |
| Delete AppContainer profile | 5.510 |
| Total child wall, scalar fixture | 145.986 |
| Additional parent fallback-cleanup process | 34.889 |

The guest-start interval overlaps the launcher's child wait; phase medians are
not additive. Compiler-reported child wall ends before the parent's fallback
cleanup. Job setup and writing are small; process/image startup and profile
lifecycle dominate. The pre-`wmain` interval includes Windows process/image
initialization and scheduling; these measurements do not attribute it to a
particular scanner or loader component.

With both launcher and scalar executable reused at fixed paths, child wall
fell to 72.812 ms: pre-`wmain` was 25.963 ms and suspended guest creation
3.899 ms. Profile creation/deletion stayed 16.075/5.425 ms. This comparison
reuses two images, so it does not isolate the gain from a reusable launcher
alone; a normal fresh build still needs a fresh guest image.

Containment-preserving options, **proposals only**: disarm fallback cleanup
after a fully validated terminal outcome and successful launcher exit (keep it
for every error); install/reuse the pinned launcher image while retaining a
fresh guest image/profile/job; or measure a trusted launcher broker that still
creates a fresh profile/job and never loads generated code. Reusing an
AppContainer profile or weakening job/capability limits is not proposed.

### Frontend parallel limits

At 10k/22 workers, the diagnostic build measured these costs (ms):

| Pass | Whole stage | Outside definition workers | Ordered merge | Largest body |
| --- | ---: | ---: | ---: | ---: |
| Type check | 476.950 | 192.921 | 108.683 | 132.949 |
| Semantic graph | 384.152 | 156.221 | 64.105 | 111.548 |
| Elaboration, two passes | 225.375 | 58.495 | 8.333 | 44.646 / 55.369 |
| SSA | 231.525 | 75.100 | 0.608 | 103.905 |

Ordered merge is inside the worker-pass wall interval; the largest body's work
can overlap other bodies and merge. Parsing (292.415 ms), resolution (18.744),
source metadata (23.197) and admission (57.677) also remain serial. Declaration
indexing/environment setup and graph assembly/validation sit outside the
definition pools. The benchmark's single large `main` is an indivisible body
in each pass. These serial pieces, ordered merges and bounded queue waits
explain why frontend scaling stays far below 22x. Its budget-sensitive queues
were not changed by this backend fix.

Starting the largest codegen body first **with the old ordered collector**
alone changed 10k Cranelift from 415.413 to 406.114 ms in a separate paired
experiment: other workers filled their one-result buffers and blocked. The
retained codegen-only collector removes that coupling. It retains one result
per admitted function and uses no sorting or changed SHA-256 identity rule.

The allocation-recording approval is recorded in
[Decision 0054](../../../spec/decisions/0054-shared-native-lowering.md).
This speed round keeps production recording full; the approved real-resource
local-receipt implementation is still pending. Host mediation and containment
are unchanged. Interpreters remain the default. Stop after this speed round:
G5 sharing, the safety gate, caches/lazy generation and LLVM migration are
paused while the owner sets a new plan; none has started in this round.

### Validation at the speed-round stop

The final SDK-fix compiler sources match the inputs used for the completed
workspace runs on both OSes. `scripts/check.ps1` (fmt, workspace clippy with
warnings denied, all-target workspace tests, release CLI build and scoreboards)
and the six runner unit tests pass on each. The interrupted Windows corpus run
was resumed using the identical SHA-256 release binary and its completed
corpus results; all 19 corpora are included.

| Gate | Windows | Ubuntu 24.04/WSL |
| --- | ---: | ---: |
| Workspace passed / failed / ignored | 1,376 / 0 / 82 | 1,377 / 0 / 82 |
| Runner unit tests | 6/6 | 6/6 |
| Settled probes, before -> after | 495/495 -> 495/495 | 495/495 -> 495/495 |
| Lowered and native matching, before -> after | 404/406 -> 404/406 | 404/406 -> 404/406 |
| Byte-identical default transcripts | 559/559 | 559/559 |

All corpora use `--compare-workers --compare-lowered --compare-native`, including
native `speed` and `none`. The 64 provisional cases remain separate. Workspace
identity/projection tests and serial/parallel complete-object tests pass;
SHA-256 identity rules are unchanged. No `.anvl` probe or `expected.json` has
changed from `85b662cc`. Main was fast-forwarded to that exact commit after
the original both-OS checks; Actions and all other branches were left alone.
