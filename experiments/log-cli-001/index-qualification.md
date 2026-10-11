# Indexed-write adversarial tests and measurements

Date: 2026-09-06. Scope: requested qualification, not an optimization or LOG-002
completion. Production compiler/runtime code was not changed in this checkpoint.

This baseline is retained unchanged in meaning. A subsequent owner-requested
[storage optimization](index-storage-results.md) addresses the measured overhead;
its results and raw samples are recorded separately.

## Correctness

71 tests pass on each of Windows and Ubuntu for `anvl-elaborate` and `anvl-wasm`.
Three added test methods cover:

- RHS/index call counts, RHS failure preventing designation, nested panic copyback,
  and an index-side mutation retained when the final bounds check fails;
- five forged SSA updates: missing operand, non-usize index, wrong replacement,
  wrong result type and affine result ownership; read/let and wrong-type source
  targets are also rejected;
- the scalar Wasm backend rejects a verified program containing an indexed update.
  This proves rejection, not backend implementation or component qualification.

Each source/SSA adversarial case runs with W32 and W64 target semantics. Successful
execution comparisons use full semantic observations and explicit expected outputs.
The new tests passed existing behavior; no artificial failing baseline is claimed.
An initial lint failure for a constant assertion in the measurement example was
fixed with an ordinary debug-build refusal. Final lint and whitespace checks pass.

## Reproduction and method

Run `cargo run --release --locked --offline -p anvl-elaborate --example measure_index_writes`.
Then run `python -B experiments/log-cli-001/summarize_index_measurements.py` with
the Windows and Ubuntu CSV paths. The summarizer rejects missing/duplicate cells.

The example uses existing source compilation/reference/SSA execution and no new
dependencies. Source compilation and initial input construction are outside the
measurement; each input clone, interpreter setup, execution and observation
construction are inside. Every result is checked against both a hand-calculated
return/updated array and the full reference observation. Setup is not optimized
away with unused results; `black_box` also discourages elision.

Matrix: 16/256/4096 u8 elements, 1/64 writes, 0/4 logical snapshots of the initial
buffer, target W64. Snapshots are read after the writes; implementations may share
equal versions. One warmup per engine/cell, followed by seven samples alternating
engine order: 168 retained samples per OS, 336 total. Final OS runs were sequential,
after our builds and tests finished. The desktop was not otherwise isolated or
CPU-pinned, and timing outliers are substantial; all samples are retained.

Host: Intel Core Ultra 9 185H, 16 cores/22 logical processors; Windows build 26200;
Ubuntu via WSL2 kernel 6.18.33.2-microsoft-standard-WSL2. Both compilers: rustc 1.96.0
(ac68faa20), LLVM 22.1.2; x86_64-pc-windows-msvc / x86_64-unknown-linux-gnu.

The example-only allocator forwards valid requests to `System` with non-allocating
atomic counters. Its direct allocation/grow/shrink/free self-check verifies count,
requested bytes, peak and restored live baseline before sampling. No production
allocator or unsafe production code was added. Failed realloc preserves old
accounting. Counts are observed release-build allocation/reallocation calls;
reallocation contributes its full new requested size. These are **Rust host heap**
measurements, not ANVL semantic allocator events, copied-byte instrumentation or RSS.
Peak is incremental live requested heap above the pre-run baseline, excluding
allocator metadata, fragmentation, stack, and transient internal realloc overlap.
Retained bytes are sampled with the final observation still alive. Atomic accounting
perturbs timing, especially allocation-heavy code; it is not an uninstrumented
throughput benchmark. See the [GlobalAlloc safety contract](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html#safety)
and [black_box limitations](https://doc.rust-lang.org/std/hint/fn.black_box.html),
reviewed 2026-09-06. Allocation behavior is not a language semantic guarantee.

## Results

Largest buffer, 64 writes; medians from seven instrumented samples:

| Engine / snapshots | Windows ms | Ubuntu ms | Allocation calls | Cumulative requested MiB | Peak extra requested MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reference / 0 | 0.774 | 0.542 | 3,391 | 2.06 | 0.82 |
| SSA / 0 | 91.567 | 111.968 | 83,166 | 509.81 | 3.38 |
| Reference / 4 | 3.528 | 1.286 | 3,528 | 5.82 | 2.32 |
| SSA / 4 | 397.153 | 271.374 | 109,004 | 1,047.41 | 6.39 |

All four cases retain 393,312 incremental requested bytes at the measurement end,
mostly the observable updated array in the host's tagged RuntimeValue representation.
This is not a 393 KB native representation claim for an ANVL 4096-byte buffer.
For SSA / 4, individual timings range from 303.569 to 3301.450 ms on Windows and
221.626 to 2125.246 ms on Ubuntu. Do not infer an OS winner or precise speed ratio.

[All summaries](index-measurements.json), [Windows raw samples](index-measure-windows.csv),
and [Ubuntu raw samples](index-measure-ubuntu.csv) are archived. Hashes and test
receipts are recorded in results.json. The preliminary Windows run overlapped
other work and is excluded from these reported final figures.

## Interpretation and next action

Correctness controls passed, but current SSA interpreter allocation traffic is
unsuitable as evidence of efficient streaming. With no snapshots, allocation
traffic is roughly 247 times the reference path for this case, while peak live
requested heap is roughly four times as large. Most traffic is temporary, not a
permanent half-gigabyte retained buffer or demonstrated memory leak.

This is consistent with observed `Frame::language` value cloning, ArrayUpdate
operand cloning and SSA execution overhead. These measurements do not attribute
every allocation to one instruction, and do not measure a native backend.
The next justified experiment is allocation/copy attribution followed by a bounded
comparison of owned-value SSA updates against compiler-internal checked address/store
or safe last-use reuse. Preserve snapshots, bounds/panic provenance and copyback;
rerun this same matrix before selecting an optimization. No language redesign or
source-level references are required merely to investigate that option.

Records/text, application-sized witnesses, production performance qualification
and full integration remain open. No optimization was silently implemented here.
