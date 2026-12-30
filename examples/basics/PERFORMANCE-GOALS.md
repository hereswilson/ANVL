# ANVL performance goals and build modes

## Developer Alpha priorities

**Complete self-hosting first.** Follow the [compiler migration plan](../../PLAN.md#complete-self-hosting-first).
Across the three streams below, address self-hosting blockers, correctness
and regressions ahead of speculative optimization. Keep one owner per
experiment and serialize builds and timings.

**Check complexity regressions alongside front-end edits.** Start with the
[scanner and parser trial](../../research/feature-comparison-and-prospects-2026.md#complexity-regressions-in-the-bootstrap-front-end).
Compare valid, malformed and repaired inputs. Separate proven bounds,
measured growth and unknown costs. Identify the path and input driving
extra work or memory, including diagnostic cost. Keep advice optional:
no estimate changes admission, verification, safety checks or budgets.

### Compiler and development performance

The compiler and tooling owners should shorten the edit and verification loop.
At 1,000 functions aim for a dev rebuild ≤300 ms and edit through correct
result ≤1 s. Use the [paired edit](bench/README.md#paired-edit-benchmark)
to compare private-body and interface/effect changes against fresh work.
Measure resident checks, lowering, code generation, linking and packaging
separately, then measure the whole edit through the correct answer. Fewer
recompiled bodies alone do not establish a faster build.

Use the [Forge worktree benchmark](bench/README.md#worktree-benchmark)
to compare a second checkout with its first actual edit, then four
concurrent builds and four distinct edits. Keep wall time through all correct
answers separate from individual rebuild times. Compare equal job budgets,
total CPU, peak tree memory and disk use before adopting shared storage.
Reject stale results or a warm win that hides slower edits.

Use the [Pulse comparison](../../research/feature-comparison-and-prospects-2026.md#pulse-and-compiler-throughput)
to guide profiling of the self-hosting path first. Compare
[verified throughput by worker count](bench/README.md#worktree-scaling)
with the slowest worker, CPU and memory. Check the resulting program's
speed and size separately from compiler speed.

### Language and execution efficiency

The runtime owner should separate launch through exit from kernel time and
stream waits. Compare one row, simple and varied inputs. Count copies,
allocations and parent plus worker memory. Never score a bounded stop as
completed work.

The compiler owner should improve [shared lowering](../../spec/decisions/0054-shared-native-lowering.md)
where hot loops show redundant copies or checks. Map retained and proved
checks to source and measure how often they execute. [Trace array updates](bench/README.md#tracing-array-updates)
before tuning instructions. Use ownership and last-use proofs to avoid
whole-array copies when no live reader needs the old value. Measure build
cost too. Require proof, snapshot and failure controls and a scalar fallback
before SIMD. Start the [Goose loop comparison](bench/README.md#goose-loop-comparison)
with independent particle updates. Keep the seed and checksum in order.

### Correctness, reliability and qualification

The application and platform owners should keep investigating intermittent Linux exit 125.
Correct LOG or CSV bytes with a missing receipt still fail. Preserve isolation,
charging, limits, first errors, partial writes and flushes. Keep the
[field-order and CSV controls](../../experiments/log-cli-001/plan.md#current-execution)
and the 250 ms stop deadline.

Test the [Linux terminal decision](../../research/feature-comparison-and-prospects-2026.md#finite-state-application-logic)
with stale and malformed event sequences before launching processes. Compare
faults caught, launches avoided and overhead against fresh [OS controls](../../experiments/log-cli-001/live-cli/linux_supervisor_tests.py).
Check both successful and failing workers, including immediate exits.

### Lessons across all three streams

- **Invalidate by dependency.** Apply the [Blood trials](../../research/feature-comparison-and-prospects-2026.md#incremental-build-and-bootstrap-trials)
  to compiled bodies, ownership summaries and eligible no-I/O test results.
  Change a callee without changing its caller. Invalidate all affected work;
  fall back to full verification when dependencies are uncertain. Keep the
  fresh bypass and recompute-and-compare under [0052](../../spec/decisions/0052-build-modes-and-cache-correctness.md).
  Report over-invalidation, executions, verified reuse and omissions separately.
  Use the [Buk comparison](../../research/languages/buk.md) to separate
  caller-visible access changes from private edits. Count direct callers,
  function-value users and independent siblings against fresh checks.
- **Measure immediate completion separately.** The [MoonBit report](https://x.com/guest0x0/status/2135569176991564223)
  concerns async functions that never suspend. It establishes no ANVL speedup
  or async requirement. Compare unchanged checks with edits, ready input with
  blocked reads, and immediate worker exit with delayed exit. Count setup
  work avoided and reject differences in answers, errors, accounting or cleanup.

### Shared measurements and targets

Keep the [six full kernels](bench/README.md#anvl-benchmarks), inputs and answers
fixed. Compare each package separately on the same host and session:

- **Competitive:** launch-to-exit median ratios to checked Rust, geometric
  mean ≤1.10× and worst ≤1.50×. [December 13 compact](bench/README.md#compact-packages-december-13-2026)
  measured 1.53× and 2.60× (particles), not a current score.
- **Leadership:** beat the fastest equivalent correct peer beyond noise on
  repeated matched runs and held-out workloads. Report losses and missing peers.
- **10× stretch:** one tenth of the fastest correct peer time per workload
  or build phase. Planning only, not a gate or evidence of authoring speed.

Retain [Blood v0.0.19](https://github.com/anomalyco/blood/releases/tag/v0.0.19) as an opt-in release peer for the six kernels.
The December 22 edited checks took 53.89 ms (Blood) and 238.67 ms (ANVL) with
different checking obligations. Blood's default dev link failed and its opt-in
x64 launch exited 126. Keep both failures visible and compare on one OS.

**Secondary aspirations** (research only, not ratified gates):

| Measure | Competitive | Leadership | Stretch |
|---|---:|---:|---:|
| Startup through first correct minimal result | 20 ms | 5 ms | 1 ms |
| One-function incremental rebuild | 300 ms | 100 ms | 10 ms |
| Edit through correct result | 1 s | 250 ms | 100 ms |
| Peak RAM, parent and worker together, vs Rust | ≤1.2× | ≤1× | ≤0.5× |
| Shipped bytes, including required adapters | ≤Go | ≤Rust | ≤C |

Compare clean dev compilation against Go separately, aiming for parity.
Parent-only memory samples cannot establish the combined RAM target.

Outside the fixed series, reuse [native-tools Levenshtein](../native-tools/README.md#measure-computation)
with held-out inputs and test nested loops at 100M and 1B **total** iterations.
Then broaden to hash tables, trees, graphs and images. Add matched C++
comparisons where contracts permit. Compare scalar, auto-vectorized and
explicit SIMD on one core. Keep multicore, Metal GPU and FPGA trials separate;
count setup, transfers and synchronization. These are not feature commitments.

The tooling owner should start the [opt-in Rattle comparison](bench/README.md#experimental-rattle-comparator)
with proof-enabled Fibonacci and a result-changing edit. Keep Rattle outside
the six-kernel ratios until parity. Use [Eklund’s findings](../../research/feature-comparison-and-prospects-2026.md#rattle-benchmarks-2026-12-21)
to design a matched LOG CLI diagnostic covering startup, peak memory,
exact output and first errors.

Within each stream, choose the largest reproducible end-user gap and test
one mechanism at a time. Run focused checks and measurements throughout.
Repeat independently with a held-out control; reject noise or costs merely
shifted elsewhere. Combine matched measurements and regression checks at
batch boundaries. Run full assurance at milestones.

### Work to verify next

The December 21 audit identified work to test, not speedups. Start with
completion, then measure each proposed change against the unchanged path.

| Owner | Finding or experiment | Keep or reject |
|---|---|---|
| Platform | A historical [Linux CSV run](../../experiments/log-cli-001/live-cli/csv_tests.py) passed 80/88. Two stop-post timeouts did not explain all eight failures. The [current supervisor](../../experiments/log-cli-001/live-cli/linux_supervisor.py) checks the same parent cgroup before, during and after execution and reads its final `memory.peak`. | Recheck both exit paths. Reject missing evidence, a wrong parent or generation, and unconfirmed cleanup. A clean replay alone does not resolve intermittent exit 125. |
| Runtime | Separate launch, kernel and exit on zero and nonempty inputs. Test reuse of the verified launcher only, with a fresh isolated worker every time. | Reject stale identity, retained state or a wall-time loss. In [Windows LLVM compilation](../../crates/anvl-native/src/shared/native/process.rs#L125), test skipping the unused launcher write (line 38), never the execution launcher. |
| Application | The [worker](../../crates/anvl-host/examples/anvl-log-worker.rs#L159) assembles and [compiles](../../crates/anvl-elaborate/src/log_stream.rs#L212) fixed LOG/CSV source per invocation. Profile preparing it once, including cold cost and invalidation. | Bind source, policy and limits; keep independent validation, dynamic argument and I/O admission, and all work debits. |
| Streams | Avoid the discarded [LOG fallback copy](../log-analysis/application.anvl#L61) on unchanged unsplit lines. Measure buffer conversion and padding separately. | Retain split, escaped and malformed lines, dirty tails, short writes and [exact admission stops](../../experiments/log-cli-001/plan.md#csv-admission-boundary--2026-12-21-f299). |
| Compiler | Profile duplicate discovery and map construction. Test reuse before [SSA lowering](../../crates/anvl-ssa/src/lib.rs#L6559) and precomputed [last-use flags per edge](../../crates/anvl-ssa/src/interpreter.rs#L2033). | Compare fresh and edited builds. Keep independent checks and charges; fall back on uncertain bounds, aliases or stale dependencies. |
| Runtime | Count [collection path allocations](../../crates/anvl-ssa/src/interpreter.rs#L67) before reusing scratch space. | Check nested access, snapshots and first faults; defer if allocations are minor. |
| Test tooling | In native [function](../../crates/anvl-native/tests/shared_function.rs), [array](../../crates/anvl-native/tests/shared_array.rs) and [heap](../../crates/anvl-native/tests/shared_heap.rs) helpers, try 10 → 2 interpretations per input, one per target, **only after structural equality** across five worker counts. | Keep both verifier routes, every transcript, native runs and independent answers. |
| Test tooling | For full [LOG replays](../../crates/anvl-elaborate/tests/log_application.rs#L237) testing execution only, trial a prepared-program API: 6 → 2 compilations, one per width. | Keep cold compilation tests and separate admission, execution and validation for each engine and transcript. |

The [six optional local reuse suites](../../scripts/check.ps1#L167) recorded
254.4 s of test-body time in one run, not guaranteed savings. Defer low-value
bootstrap repeats and further platform expansion until evidence justifies
them. Preserve Wasm and bounded AnTT/Lean checks.

### Research priorities after current blockers

These trials are not acceptance gates. New language semantics require Wilson’s approval.

| Priority | What ANVL does today | Trial |
|---|---|---|
| 1. Interprocedural ownership and borrow summaries | [Access checks](../../spec/decisions/0025-bounded-second-class-access.md) track `read` and `inout` within a function. | Use callee summaries to skip array copies across calls. Compare bytes copied and elapsed time with conservative copying. Require identical results and errors under aliasing, hidden mutation in a nested call and a stale summary after an edit. |
| 2. Refinement types | [Contracts](../../spec/decisions/0026-bounded-closed-effects-contracts-resources.md) keep runtime checks unless proved. | Validate an untrusted index once against the live length. With length 2, accept 1 and reject 2 even if capacity is larger. Restore checked access after a length change unless the proof still holds. |
| 3. Selective linear types | [Affine ownership](../../spec/decisions/0024-bounded-root-place-affine-flow.md) permits dropping unused values. | Require one selected resource to be completed or cancelled exactly once on every branch, including early errors. Reject both double use and abandonment while retaining ordinary affine drops. |
| 4. Compositional formal verification | [AnTT trials](../../research/AnvlProofs.antt) and [seven test-only Lean obligations](../../spec/decisions/0037-bounded-mechanized-assurance-bridge.md) cover models, not whole programs. | Extend the [account example](programs/08_bank_state_machine.anvl) with that resource and a contract. Predict effects, borrowed account state and cleanup independently for success, rejection and contract failure. Require counterexamples for a lost update or skipped cleanup. |

## How to use the targets now

The [targets](#targets) guide comparisons. The October proposal below records
the starting point. See [Developer Alpha priorities](#developer-alpha-priorities)
and the [product goals](../../PROGRESS.md#product-goals).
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

The experimental [executable build modes](../../README.md#choose-an-executable-build-mode)
make three opt-in routes explicit. `development` retains the checked
Cranelift development package, `isolated-release` selects the checked compact
LLVM package, and `native-release` links an ordinary executable only for the
existing verified freestanding scalar subset. Use the latter for trusted
components. Its OS execution boundary differs from the isolated worker
routes. Testing and assurance are independent of executable selection.

Preserve the benchmark identities and historical comparisons.
The December 22 compact Levenshtein package was about 92% smaller with
isolation retained. Measure compact deployment separately, including build
cost and whole-process latency.
`anvl-dev` maps to development, `anvl-compact` to isolated release, and the
existing `anvl-release` label remains the hosted LLVM source-rechecking
package. The ordinary native-release route belongs in a separate bounded
freestanding comparison. Report matched input, exit, output, build cost,
launch-to-exit and containment differences. LOG and CSV comparisons retain
their private supervised streaming route and independently checked Rust and Go
answers. Keep unsupported or incomplete workload results visible.

Following [0046](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md),
extend the ANVL scanner/parser bootstrap comparison through an edit and malformed
input, retaining Rust for comparison and recovery. Keep stage convergence,
diverse compilation and qualification obligations before any replacement.

## What to measure next

1. **Keep the LOG field-order regression.** [F52](../../experiments/log-cli-001/plan.md#private-log-and-csv-delivery--2026-12-17-f52)
   passed all six orders on both hosts. This supersedes the original next step
   below; retain it as the historical failure case.

   [Replay E16](../../experiments/log-cli-001/plan.md#replay-the-e16-worker)
   with 192 valid rows. Keep values and whitespace fixed, moving `level` before
   `service`. The [E16 results](../../experiments/log-cli-001/results.json)
   show 85 correct bytes in the original order. Reordered input hit
   `ValueElements` and exited 125 with empty output. Require the same 85 bytes
   under unchanged limits and charging rules. Preserve preflight, first-error
   order and line numbers. Rerun malformed inputs, limit boundaries and all
   88 CSV controls (87 at F52). [Anthropic’s migration](https://www.anthropic.com/research/migrating-api-to-rust)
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
