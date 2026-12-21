# ANVL performance goals and build modes

## How to use the targets now

The [targets](#targets) guide comparisons. The October proposal below records
the starting point. For current priorities see [product goals](../../PROGRESS.md#product-goals).
Accepted decisions settle several of the original questions.

- Under the [0050 G5 amendment](../../spec/decisions/0050-generic-compilation.md),
  v1 records layout keys and emits one body per concrete generic instance.
  Sharing bodies requires separate approval and must be qualified before
  Cranelift can become the default dev backend.
- [0051](../../spec/decisions/0051-numeric-conversions.md) specifies explicit
  conversions. Test the accepted forms in the [conversion corpus](conversions/expected.json).
- [0052](../../spec/decisions/0052-build-modes-and-cache-correctness.md) keeps
  release overflow checks unless proven unnecessary. Compare cached answers
  with fresh ones, and compare dev with release on the same programs. A new
  `unchecked` block still requires an owner decision.
- [0053](../../spec/decisions/0053-cranelift-dev-backend.md) selects Cranelift
  provisionally for native dev. Its safety gate remains open.
  [0054](../../spec/decisions/0054-shared-native-lowering.md) specifies the shared
  lowering. Worker agreement and interpreter tests leave backend parity open.

The [CLI](../../crates/anvl-elaborate/src/bin/anvl.rs) now accepts limits such
as `--transitions` and `--value-elements` and [displays aggregates](../../crates/anvl-elaborate/src/bin/anvl/display.rs).
The [match probe](47_match_break_arm_first.anvl) and [generic helpers](programs/11_generic_helpers.anvl)
passed in the December 13 replay. Reproduce remaining limits on current inputs.
Keep [clean builds](bench/README.md) separate from incremental and edit-to-run
measurements. The [benchmark configuration](bench/bench.json) uses Cranelift
for `anvl-dev` and experimental hosted LLVM for `anvl-release`. See the
[compact package comparison](bench/README.md#compact-packages-december-13-2026) for measured
costs and remaining gaps. Use `--require-all` to reject missing toolchains.

## What to measure next

1. **Make the general LOG parser finish.** [Replay E16](../../experiments/log-cli-001/plan.md#replay-the-e16-worker)
   with 192 valid rows. Keep values and whitespace fixed, moving `level` before
   `service`. The [E16 results](../../experiments/log-cli-001/results.json)
   show 85 correct bytes in the original order. Reordered input hit
   `ValueElements` and exited 125 with empty output. Require the same 85 bytes
   under unchanged limits and charging rules. Preserve preflight, first-error
   order and line numbers. Rerun malformed inputs, limit boundaries and all
   87 CSV controls. [Anthropic’s migration](https://www.anthropic.com/research/migrating-api-to-rust)
   illustrates why representative comparisons matter. At one point about 98% of tests
   passed while only about a quarter of production inputs matched. Use synthetic
   fixtures with independently derived answers.

   In [`parse_record`](../log-analysis/kernel.anvl), trace repeated
   use of 65,536-byte values. Measure allocations and bytes copied separately
   from logical charges. If copying is minor, drop the storage experiment.
   Otherwise, following [Go’s profiling guidance](https://go.dev/doc/gc-guide),
   try local storage only where references cannot escape. Check aliasing and
   lifetimes against ANVL’s ownership rules, with [Rust borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
   as a comparison.

2. **Measure developer feedback.** [Laravel’s M4 Pro study](https://laravel.com/blog/laravel-rust-benchmark)
   found median builds after a small route edit took 1.2 seconds in Go and
   1.1 seconds in Rust. Keep cloud, local cold and edit results separate. For ANVL’s
   [paired 1,000-function benchmark](bench/README.md#paired-edit-benchmark), measure clean build, one-function
   rebuild, launch through verified result and total edit-to-result time.
   Derive both answers independently while leaving the caller unchanged.
   Compare fresh and reused builds. Measure how much work it takes to
   invalidate reused type and SSA proofs when their inputs change. The
   [bounds tests](../../crates/anvl-native/src/shared/native/conformance/bounds.rs)
   must retain checks after index changes. Require fresh admission and reject stale results.

3. **Profile release particles.** Hold particle count and steps fixed per pair.
   Compare cold and repeated launches, separating startup from worker execution.
   Measure peak memory across parent and worker together alongside parent-only figures.
   Keep runtime checks unless safety is proved. [Guard mutation tests](../../crates/anvl-native/src/shared/tests.rs)
   must still reject removed or inverted guards.

4. **Measure [deployment efficiency](#deployment-efficiency).** Start with the
   same telemetry answers in a compact executable and an offline page.

Keep diagnostic runs separate. Retain rejected comparisons and prefer the simpler
version when gains fall within noise. [PlanetScale’s Go and Rust comparison](https://planetscale.com/blog/go-vs-rust)
suggests comparing the upfront cost of proofs with repeated runtime bookkeeping
on the same workload. That tradeoff depends on the program. Revisit scheduling
and memory architecture only when a supported workload justifies it.

## Deployment efficiency

Reduce the time and resources a user needs to get the first correct result.
Measure native packages, Core WebAssembly and embedded images separately.
Count shipped bytes including adapters and bundled runtimes. List required host
dependencies. Track sampled peak and steady memory, warmed throughput and build
cost separately. Hold inputs, contracts, isolation and budgets fixed. Disclose
unsupported inputs and features. Dropping checks earns no speed credit.

ANVL precompiles source to portable Wasm. The engine still compiles and
instantiates it. Resolve work statically and include only needed runtime features
where proved safe. Compare one change with a matched baseline, including costs
shifted to the build or host, before considering a new default. The
[telemetry validator](../telemetry-validation/validator.anvl) has no `inout`
parameters, yet the [Core emitter](../../crates/anvl-wasm/src/component_core.rs)
declares one fixed 64 KiB page. Next, measure that reservation against the
[deployment baseline](bench/README.md#deployment-efficiency) while preserving
[admission](../../crates/anvl-wasm/src/component_admission.rs) and adapter
compatibility. Capacity alone says nothing about RSS savings.

Microsoft’s [NativeAOT Wasm issue](https://github.com/dotnet/runtime/issues/132798)
is open for the .NET 12 milestone. Its existing [Blazor AOT guidance](https://learn.microsoft.com/en-us/aspnet/core/blazor/webassembly-build-tools-and-aot?view=aspnetcore-11.0)
illustrates why faster computation can still mean a larger download.

### Fast development and compact deployment on Windows x64, December 18, 2026

For quick feedback, use `anvl run`. It verifies SSA but executes only the
reference interpreter. Add `--compare-ssa` to run both interpreters and
check agreement. Commit checks require that comparison on both scoreboards.

For deployment, `build --native` rechecks embedded source at startup.
The [compact AOT package](../../README.md#build-a-compact-executable)
from `build --native --release` ships neither compiler nor interpreter.
It validates the package, inputs and results and runs an isolated worker.
Freestanding LLVM export is a separate, restricted option for acyclic
scalar functions without effects or panic paths.

| Windows x64 with Cranelift | [Telemetry validator](../telemetry-validation/validator.anvl) | [Prime sieve](programs/02_prime_sieve.anvl) |
|---|---|---|
| Plain run / fresh native run | 24 / 365 ms | 57 / 370 ms |
| Dev / compact executable | 17,960,455 / 831,100 bytes | 17,960,446 / 831,251 bytes |
| Dev / compact warm launch | 241 / 219 ms | 230 / 191 ms |

Times are medians through process exit across three runs or five warm
launches per mode. Sizes repeated across two builds. First launches varied
widely. Compact compiler preparation took about 128 s once, outside app builds.
Both unstripped dev workers reserved about 11 MiB of static virtual storage,
even for scalar telemetry. Roughly 5 MiB went to `owned_table`, 2 MiB to
`drop_tasks` and 4 MiB to `report_frame`. These figures do not measure RAM use.
Measure peak physical memory for the parent and worker together.

In six separate native profiles, SDK verification and linking took 92–95%
of build time. Median child times were 174 and 469 ms respectively.
The kernels took only 0.014 and 0.066 ms within those times.

Across 21 validator edits per mode, resident compilation and admission took
837 µs fresh versus 751 µs with reuse at the median. One body check and no
SSA proofs were reused per edit. The ranges overlapped, so savings remain
inconclusive.

Before considering a JIT, profile worker launch, test reuse of SDK and link
results against fresh builds and specialize runtime code only where proven
safe. Preserve isolation and input validation. Remove only checks proven
redundant.

## Original proposal

Proposal, October 10, 2026. Use it once milestones 2–3 are done (basic programs
run). It adds targets and modes; it is not a new process. The corpus and
`bench/` are the evidence, and results are compared run to run.

## Owner goals

- Runtime speed like Rust or faster.
- Compile speed like Go: edit-to-run should feel instant.

## What the existing design already says

- Backends: interpreter, Core SSA, WebAssembly, LLVM, "later fast JIT" (guide §24).
- Native code: direct LLVM lowering from verified Core SSA (N02 in
  [native-backend proposal](../../experiments/native-backend-001/proposal.md)). Cranelift is noted as the
  compile-latency option, with a targeted experiment requested.
- An incremental, demand-driven query compiler (§45), an optimization
  architecture and validated autotuning (§46–47).
- Contracts are "check-and-prove" (D-09). MODE-001/MODE-003 and TUNE-003 forbid
  modes or optimizations that silently weaken semantics.
- No numeric targets anywhere, only "measure, budget, make no superiority
  claims." The targets below fill that gap.

## Build modes

| Mode | For | How it runs |
|---|---|---|
| **dev** | Writing code | Fast simple backend, every check on, debug info, incremental rebuilds |
| **test** | Proving things out | Reference and SSA interpreters plus compiled code compared on the same inputs; contracts checked; fuzzing |
| **release** | Shipping | LLVM optimized; checks kept unless proven unnecessary; optional profile-guided tuning; size as an objective option |
| **assure** | Milestones, release candidates, critical code | Translation validation, the independent semantic oracle, reproducible builds, evidence records |

Principles:

1. **One meaning in every mode.** A program that panics on overflow in dev also
   panics in release (MODE-001, MODE-003).
2. **Release removes only checks the compiler proves can't fail**, using
   contracts, value ranges, value semantics (no hidden aliasing) and declared
   effects. All other checks stay.
3. **Opt-outs are visible in source:** the named wrapping and saturating
   operations (INT-001 families) and a scoped, capability-gated `unchecked`
   block (design open). Never a global flag.
4. **Check report:** release builds can list the checks that remain, with
   locations and why each couldn't be proven, so a contract or restructure can
   remove it.
5. **The interpreters are the test oracle,** not the dev runtime.
6. **Heavy qualification lives in assure mode,** run at milestones and releases,
   not on every edit.

## Targets

Measure on the owner's Windows machine with `bench/bench.py`. The Windows
baseline, toolchain versions and retained result JSONs are in
[bench/TOOLCHAINS.md](bench/TOOLCHAINS.md). The reference numbers below come
from a 2-vCPU Linux cloud VM on October 10 and are for scale only.

**Run time** (`python bench/bench.py --anvl ../../target/release/anvl.exe run --size full`), relative to `rust-release`.
The comparisons with checks kept (`*-checked`, `zig-release-safe`) are the
like-for-like ones, because ANVL always checks arithmetic. Matching the
unchecked builds means proving most of those checks away.

| Measure | Target | Reference today |
|---|---|---|
| Release, geometric mean | ≤ 1.10× `rust-release-checked`; stretch ≤ 1.0× `rust-release` | `c-release` 0.85×; `c-release-checked` 1.34×; `rust-release-checked` 1.31–1.46×; `go-release` 1.34–1.39× |
| Release, worst kernel | ≤ 1.5× `rust-release-checked` | `rust-release-checked` worst ~2.0× (fib) |
| Dev, geometric mean | ≤ `go-dev` | `c-dev` 2.3×; `go-dev` 2.5–2.8×; `rust-dev` 5.3–5.9× |
| Peak memory | ≤ 1.2× Rust | Rust: sieve 49.7 MB, heapsort 17.3 MB; C slightly lower |
| Binary size | ≤ Go's | C ~16 KB (shared libc); Go ~2.1 MB; Rust ~4.2 MB |

The Linux reference above has no Zig measurements. The Windows baseline in
[bench/TOOLCHAINS.md](bench/TOOLCHAINS.md) includes `zig-release-fast`,
`zig-release-safe` and `zig-debug`. Its ReleaseSafe/ReleaseFast pair is the
closest existing match to ANVL's release mode with and without proven checks.

**Build time** (`python bench/bench.py --anvl ../../target/release/anvl.exe compile`):

| Measure | Target | Reference today (1,000 functions, ~9–11k lines) |
|---|---|---|
| Dev clean build | ≤ `go-dev` and `c-dev` | `c-dev` 0.46 s; `go-dev` 0.47–0.51 s; `rust-dev` 0.67–0.69 s |
| Dev rebuild after editing one function | ≤ 0.3 s; edit-to-run ≤ 1 s | `c-dev` 0.33 s; `go-dev` 0.45–0.52 s; `rust-dev` 0.42–0.47 s |
| Release build | ≤ `rust-release`; stretch ≤ `c-release` | `c-release` 0.85 s; `rust-release` 6.5–7.0 s |
| Scaling to `--functions 10000` | dev build time grows no worse than linearly | |

**Interpreters (now, as the test oracle)**, measured with
`python bench/bench.py --anvl ../../target/release/anvl.exe run --size medium --toolchains python,anvl-interp --baseline python`:

| Measure | Target | Today |
|---|---|---|
| Program size | ≥ 10,000 lines; ≥ 10⁸ steps with configurable limits | ~10 functions; 64 KB source; 10⁶ steps |
| Speed | geometric mean within ~5× of `python` at medium size | can't finish any medium kernel (step cap or array limit); at small size ~140× slower than CPython (`fib(20)`: ~0.11 s per interpreter vs 0.8 ms) |
| Arrays | element writes update in place | the reference interpreter charges or copies whole arrays |

## Limits and bugs to fix first

Historical blockers as of October 10. See [current status](#how-to-use-the-targets-now) before prioritizing them.

1. `anvl run` hardcodes `MachineLimits::generous()`: 1,000,000 transitions. Loops
   past roughly 100k iterations stop with "execution did not produce a complete
   outcome." Make limits configurable, with defaults that run `programs/` and
   the `bench` small sizes.
2. Sieve to 1,000: the reference interpreter stops at its `ValueElements` limit,
   while the SSA interpreter returns the correct 168. The CLI reports
   "reference and checked SSA execution disagree," which reads like a compiler
   bug. Report which engine hit which limit instead. At commit 7056dd8 this also
   stops `programs/02`, `programs/03` and the `sieve` and `heapsort` benchmarks.
3. Front-end caps: source over 65,536 bytes is rejected; 30 small functions
   hit `LimitExceeded(ProvenanceRecords)`; 100 hit
   `LimitExceeded(Declarations)`.
4. Type-checker bugs: a `{ break; }` first `match` arm makes later unit arms
   fail T3001 (corpus 47, still failing at 7056dd8); `unwrap_or(Option::None,
   40_u64)` fails T3004 because `T` isn't taken from the second argument
   (`programs/11`). Corpus 46 (assignment after `loop`) is fixed at 7056dd8.
5. The CLI can't print record, array or tuple results.

## Decisions for the owner

Historical questions from October 10. See the [accepted decisions](#how-to-use-the-targets-now) above.

1. **Overflow in release.** Recommended: always checked unless proven, as
   above. The cost to close is measured: Rust with overflow checks is about
   1.3–1.5× slower here (2.1× on fib).
2. **Opt-out syntax:** wrapping/saturating calls and the scope and authority of
   an `unchecked` block.
3. **Generic compilation:** per-type copies (fast code, slow builds, like Rust),
   shared code (fast builds, like Go's approach), or shared in dev and
   specialized in release.
4. **Dev backend:** Cranelift (run the experiment native-backend-001 asked
   for), a small custom backend, or a JIT over Core SSA.
5. **Parallel and incremental compilation:** module-level parallelism plus the
   §45 query cache.

## How to measure

```
# From examples/basics; pass the CLI you just built (anvl on Unix).
python bench/bench.py --anvl ../../target/release/anvl.exe run --size full --baseline rust-release-checked --repeat 5
python bench/bench.py --anvl ../../target/release/anvl.exe compile --functions 1000
python bench/bench.py --anvl ../../target/release/anvl.exe compile --functions 10000
```

Use release builds of every tool, a quiet machine, and the median of 5 runs.
Each run saves JSON in `bench/results/`; compare against the previous run and
explain regressions in the change note.
