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

`compile` generates N small functions (at least two) in each language,
times a clean build, changes one constant in the middle function, times the
rebuild, and checks both answers. Choose a different `--functions` count if
the edit would leave the answer unchanged.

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
