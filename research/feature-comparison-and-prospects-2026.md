# Feature comparison, demand and prospective capabilities

Research baseline 2026-09-06; ANVL support/routing reviewed 2026-09-25;
comparator/landscape claims and ANVL rows rechecked 2026-10-12 (see [2026-10-12 check](#2026-10-12-check)).
Non-authoritative research and planning; no new semantics
approved. Companion to the [feature inventory](language-feature-inventory-2026.md).
That inventory owns capability IDs F01-F34 and ANVL implementation status. This
document owns comparison, demand signals and prospective-candidate routing.

The [language records](languages/README.md) provide the language-first view;
the [integration candidate view](#integration-candidate-view) below groups lessons
by shared capability. Records describe evidence depth, not a new feature queue.

The [additional-language review queue](languages/README.md#additional-language-review-queue)
records the owner's 2026-10-02 additions and consolidation requests under existing
B batches. Its initial pending states are historical; the
[expanded matrix](language-matrix/README.md) records current source reviews,
separate from the completed fifty-record campaign below. New findings join
existing F/P comparisons, not duplicate features or unsupported support claims.

Use the [feature/design evidence audit](feature-design-evidence-audit-2026.md)
for current research/experiment gaps, shared batches and latest-safe decision
points. The [concurrency comparison plan](../experiments/memory-model-001/concurrency-comparison-plan.md)
expands F19-F26/P08 and RX-CONCURRENCY-PORTFOLIO; it does not create a competing
feature register or claim that its planned threaded candidates have run.

## Product goals

**First, preserve correct programs and the limits on what they can do.** A
faster change that misses a caller, weakens a contract or widens authority
fails. Check an expected answer independently, including a case that should
fail. Keep one readable source. Try optional agent views and external proof
tools on the same task before adding complexity to ordinary edits.

Compare the current workflow with one change at a time. Hold inputs, budgets
and acceptance tests fixed. Use the [product contract](../experiments/process-018/ai-native-contract.md)
and [guide §0.10](../anvl_unified_development_guide_v0_4.md) for the full measures.
The evidence below is scoped to the linked workloads.

| Goal | What counts as improvement | Evidence and next comparison |
| --- | --- | --- |
| Faster verified changes | Less time from assignment through independent acceptance, including setup, retries and review. Report completion, failures and safe abstentions alongside median and tail time. | **Inconclusive.** The [original trial](../experiments/agent-usability-001/results.json) recorded 63 and 65 secure successes per 100. Repeat matched edits with identical checker inputs and hidden caller tests. |
| Fewer escaped defects | Fewer defects found after acceptance per accepted change, by severity, over the same follow-up window. Count planted faults caught before acceptance separately. | **Prevention demonstrated on examples.** The [stats tests](../crates/anvl-elaborate/tests/programs.rs) now catch two out-of-range values and a bad merge. Establish a follow-up baseline before claiming fewer escapes. |
| Catch faults earlier | Compare fixed cases with each added check on the same planted faults. Record which check catches each fault first, misses, diagnosis time and extra runtime. | Use the [testing walkthrough](../examples/testing/README.md) for unit, integration, end-to-end, seeded property-based and bounded model-based tests. The CLI finds 8 for the faulty byte mask and `FW` for the bank fault. Compare diagnosis cost next. Keep finite byte enumeration separate from [formal verification of seven model obligations](../spec/decisions/0037-bounded-mechanized-assurance-bridge.md). |
| Fewer tokens per verified change | Divide total model input and output across all attempts, including failures and retries, by verified changes. Report missing usage and zero completions as unavailable. | **Open.** Compare source search with [`anvl impact`](../README.md#see-which-callers-might-change) on the same edits. Include tool context and actual model usage. Pair with review time under [0052](../spec/decisions/0052-build-modes-and-cache-correctness.md). |
| Less human review effort | Less independent human review and rework time at equal or better accuracy. Count missed impacts and false alarms on blinded examples. | **Open.** The [pilot](../experiments/agent-workflow-closure-001/README.md) explains the original 0/20 agent impact score and grading limits. Measure humans on changed, unchanged and invalid edits. |
| Competitive builds and execution | [Targets](../examples/basics/PERFORMANCE-GOALS.md) include a 300 ms one-function rebuild, 1 s edit to run and release time ≤1.10× checked Rust on geometric mean, ≤1.5× on the worst kernel. Keep memory and size visible. | **Partial.** [Compact Windows packages](../examples/basics/bench/README.md#compact-packages-december-13-2026) were 95.7% smaller at the median and took 16.5% less time across the six kernels. The 809 kB median beats Go's size. Time remains 1.53× checked Rust overall and 2.60× on particles. Profile the remaining launch cost and reuse of unchanged work. Cranelift still needs full-size array support. |
| Deployment efficiency | Reach the first validated result with fewer shipped bytes, less time or less memory at equal behavior and isolation. Account for build and host costs separately. | **Partial.** The [Windows telemetry baseline](../examples/basics/bench/README.md#deployment-efficiency) measures an 830,588-byte executable and a 9,970-byte offline page. Test the cost of the fixed Wasm memory page with admission and adapters intact. Steady memory and device results remain open. |
| Easier maintenance | A different maintainer completes a follow-up change correctly with less time, help and rework. Verify affected clients and one unchanged client. | **Open.** Use [LOG R03/R07](../experiments/log-cli-001/plan.md) when two applications share a module. Change the parser once and rerun both clients against independent fixtures. |

**When goals conflict**, keep the simpler working default if evidence is
missing or a saving shifts work to reviewers. For example, a smaller prompt
that hides an affected caller loses. A slower clean build may be worth a
faster edit loop only if both stay within their budgets. Show both results.
For the [controlled agent study](../spec/decisions/0035-causal-agent-benchmark.md)
use its preregistered success, cost and authority rules. Reopen a choice if
the advantage disappears on a new workload or a regression surfaces.

## Original roadmap

The [guide](../anvl_unified_development_guide_v0_4.md) gives the dependency order
in §64, milestones in §65 and parallel work in §83. COMP0 also appears in §66.
Count it once here. **Demonstrated** covers a bounded result with a linked test.
**Partial** identifies a working piece and an open deliverable. **Planned**
means the intended result still needs evidence here. It may have design work
or prototypes elsewhere. These judgments do not renew old qualifications.

**Where to continue** — the [roadmap audit](feature-comparison-and-prospects-2026.md#roadmap-audit)
puts dependable feedback and a real application first. Preserve the
[small programs](../examples/basics/programs/expected.json), reproduce the
16-record log limit and establish which native paths actually run. Use the
[edit and run targets](../examples/basics/PERFORMANCE-GOALS.md) to guide optimization.

**Beyond the plan** — the [idea gap review](feature-comparison-and-prospects-2026.md#idea-gap-review)
compares nine new proposals with existing work. Start with interactions between
independent edits, weak contracts and mixed text units. These are research
choices outside the milestone and selected-feature counts.

| Outcome | Status | Evidence and limits | Next check or trigger |
| --- | --- | --- | --- |
| M0 Spec authority · W0/W0I | Demonstrated | The [bootstrap](../spec/decisions/0001-authority-bootstrap.md) and generated [bindings](../crates/anvl-spec/src/lib.rs) exist. [Authority cases](../crates/anvl-elaborate/tests/authority_clarifications.rs) exercise selected language rules. | Reproduce the graph, bindings and obligation coverage at qualification. Check trace gaps separately. |
| M1A Syntax · W1 | Demonstrated | The [incremental tests](../crates/anvl-syntax/tests/format_incremental.rs) compare clean and edited parses and check formatting. | Preserve equivalence, recovery and reuse when the grammar changes. |
| M1B Static core · W2 | Demonstrated | [Effect checks](../crates/anvl-type/tests/effect_contract_resource.rs), [guards](../crates/anvl-elaborate/tests/source_guards.rs), [conversions](../crates/anvl-elaborate/tests/source_conversions.rs) and [functions](../crates/anvl-elaborate/tests/source_functions.rs) cover specific accepted and rejected forms. | Check interactions with ownership, public interfaces and generics against the [feature inventory](language-feature-inventory-2026.md). |
| M1C Execution · W3 | Demonstrated | [Semantic graph](../crates/anvl-semantic/tests/semantic_graph.rs) and [reference execution](../crates/anvl-runtime/tests/reference_interpreter.rs) have tests. The first [change workflow](../tasks/M1C-003.json) has its own bounded record. | Preserve observed values, panics, allocation failures and effect order. Reproduce change and replay results when their inputs change. |
| M1D Core SSA · W4 | Demonstrated | [Verification](../crates/anvl-ssa/tests/core_ssa.rs) and [execution](../crates/anvl-ssa/tests/ssa_execution.rs) cover checked IR and comparison with the interpreter. | Keep independently expected answers alongside agreement checks for each new source form. |
| M1E Agent service · W5 | Demonstrated | [Protocol tests](../crates/anvl-service/tests/protocol_service.rs) exercise bounded queries and checked edits. The [100-task study](../experiments/agent-usability-001/results.json) ran. A general reviewer benefit remains unproven. | Repeat controlled comparisons before promoting a new workflow. See the AI-native outcomes below. |
| M1F Independent semantics | Demonstrated | An [independent model](../crates/anvl-ssa/tests/independent_semantics.rs) checks a subset. [Independent release review](../tasks/RELEASE-001.json) remains open. | Extend the independent oracle with new semantics and obtain the separate review before public release. |
| M2 Portable backend · W6 | Demonstrated | [Core Wasm emission](../crates/anvl-wasm/tests/emitter.rs), [Component packaging](../crates/anvl-wasm/tests/component.rs) and [source cases](../crates/anvl-wasm/tests/component_source.rs) have bounded coverage. [M2-006](../tasks/M2-006.json) records a specific portability exercise. | Recheck actual engines, host limits and each target for expanded programs. No general target or safety qualification follows. |
| M3 Native baseline · W7 | Partial | [Scalar](../crates/anvl-native/tests/shared_scalar.rs), [function](../crates/anvl-native/tests/shared_function.rs) and [aggregate](../crates/anvl-native/tests/shared_aggregate.rs) tests exercise shared lowering. [0053](../spec/decisions/0053-cranelift-dev-backend.md) and [0054](../spec/decisions/0054-shared-native-lowering.md) refine the LLVM plan. [CLI](../crates/anvl-elaborate/tests/cli.rs), [native execution](../crates/anvl-native/tests/native_scalar.rs) and [standalone builds](../crates/anvl-elaborate/tests/standalone.rs) cover Windows MSVC and Ubuntu x86-64. [Linux Arm64 objects](../crates/anvl-elaborate/tests/arm64.rs) run under emulation. [Hosted LLVM](../crates/anvl-elaborate/tests/llvm_host.rs) compares checked integers through 128 bits, floats, aggregates and owned values at two optimization levels on both x64 hosts. [LLVM export](../crates/anvl-elaborate/tests/llvm.rs) covers a freestanding scalar subset. | Run the [hosted Mac fixture](../crates/anvl-elaborate/tests/hosted_llvm/darwin.py) on each architecture. Qualify Arm64 and macOS SDKs, worker isolation and packaging. General release code generation, translation validation and target tiers remain open. |
| M4 Bootstrap foundation · W8 | Partial | [Program tests](../crates/anvl-elaborate/tests/programs.rs) run vectors, ordered maps, a string builder and [word frequency](../examples/word_frequency.anvl). The compiler is still Rust. | Show a reproducible Stage-1 compiler building a meaningful subset of ANVL. |
| M5 Self-hosting · W9 | Planned | [0046](../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md) sets the bootstrap direction. No Stage-2/3 certificate is recorded here. | After Stage 1, compare successive builds and exercise a diverse build path. |
| M6 Core-1 lab · W10 | Planned | The [memory and concurrency plan](../experiments/memory-model-001/concurrency-comparison-plan.md) describes candidates. The portfolio and profile decisions remain open. | Compare memory, traits, concurrency and FFI candidates against distinct workloads and formal obligations before selection. |
| M7 Ecosystem preview · W11 | Planned | [Package identity research](../experiments/process-018/package-identity-review.md) and the [ecosystem plan](../experiments/process-018/ecosystem-validation-path.md) precede a qualified preview. | Exercise distribution, registry trust, docs, debugging, recovery and extension boundaries with pilot applications. |
| MIG0 Foreign Semantic Graph | Planned | [Migration research](../experiments/process-018/migration-lessons.md) informs the design. No foreign graph and manifest are demonstrated here. | Preserve source provenance and explicitly mark unsupported constructs in a fixture. |
| MIG1 Translation pilot | Planned | The pilot still needs a selected source subset and an independent differential harness. | Compare outputs and failures on original and translated programs. |
| MIG2 Mixed builds | Planned | Cross-language dependency tracking, generated adapters and rollback remain open. | Rebuild a mixed project, change a boundary and demonstrate rollback. |
| MIG3 Safety lifting | Planned | No reviewed migration discharges the safety obligations here. | Check a rewrite against an independent oracle and retain unresolved obligations. |
| LEAN0 Runtime composition | Partial | The restricted [LLVM export](../crates/anvl-elaborate/tests/llvm.rs) rejects effects and recursion. [Object checks](../crates/anvl-elaborate/tests/freestanding/targets.py) verify zero imports for the telemetry validator. | Derive runtime dependencies across more programs, including operations that need runtime services. |
| LEAN1 Footprint evidence | Partial | [Telemetry tests](../crates/anvl-elaborate/tests/llvm.rs) check for runtime imports. The opt-in [firmware test](../crates/anvl-elaborate/tests/freestanding/boards.py) checks image and stack budgets on two emulated boards. The [kernel benchmarks](../examples/basics/bench/README.md) cover other workloads. | Measure physical devices and attribute bytes, startup and memory to required features. |
| DOM0 Domain pilots | Planned | The guide's reference applications are candidates. Two qualified packs for different profiles remain open. | Reproduce two useful vertical slices against their respective profile limits. |
| COMP0 Cross-language comparison | Planned | [M1E-004](../tasks/M1E-004.json) compares workflows inside ANVL. A version-pinned comparison across languages is outstanding. | Freeze matched correction tasks and report correctness, costs, latency, memory, failures, security, maintainability and review burden. |
| ADOPT0 Developer preview | Planned | The [agent workflow pilot](../experiments/agent-workflow-closure-001/README.md) leaves the preview bundle and external pilots open. | Test versioned documentation and skills against a no-skill control across agents, then report startup, enterprise and regulated pilots. |

### Reading the native and application plans

**Windows native execution, December 13, 2026.** A per-user installation
of MSVC `14.44.35207` and Windows SDK `10.0.26100.0` matched all ten
Windows [SDK hashes](../crates/anvl-native/src/shared/native-sdk.json)
including Clang and the linker. The [SDK lookup](../crates/anvl-native/src/dev_sdk.rs)
selects one layout with matching header versions before checking the pins.
The x64 release CLI returned 42 with `--native-opt none` and `speed`.
Both modes matched the interpreters on the ten [telemetry cases](../examples/telemetry-validation/browser/build.mjs).
Across all 19 [example suites](../examples/basics/run.py), 496 of 496
settled cases passed. Both native modes matched all 313 values and 57
panics. The other 126 cases checked rejection. With provisional probes
included, 405 of 406 expected executions reached native comparison and
matched. Function-value case 17 stopped at `O4002` as on Ubuntu.
At `cc69372` the [standalone command](../crates/anvl-elaborate/src/bin/anvl/build.rs)
rejected Windows builds. It now packages a Windows x64 PE executable with
its source and linked worker. Launch still goes through AppContainer.
With no compiler on `PATH`, the packaged telemetry validator returned 0,
1 and 4 for in-range, invalid and above-range readings at each optimization
level. The [standalone tests](../crates/anvl-elaborate/tests/standalone.rs)
cover corruption, overwrite refusal, checked panics and the 65,536-byte UTF-8 limit.

The Windows x64 host also cross-compiled the CLI for x86 and Arm64.
The x86 interpreter returned 42 on the quickstart and passed all 46
settled basic probes and all 11 programs (600-second per-program timeout
for the debug build). It rejected `--native` as expected. The Arm64 PE
header was checked, with execution still unverified.

**Hosted LLVM, December 13, 2026.** On Ubuntu x86-64, both optimization
levels matched all 370 executable settled probes, including 313 values
and 57 panics. The other 126 settled probes check rejection. The
[array regression](../crates/anvl-elaborate/tests/llvm_host.rs) checks
that the insertion sort uses one 4,000-byte array slot and keeps bounds
checks. Full sieve and heapsort now run on both x64 hosts. The
[Windows measurements](../examples/basics/bench/README.md#compact-packages-december-13-2026)
separate process time from worker execution and clean builds.
Clang produced hosted Mach-O objects for Intel and Apple Silicon at both
levels. The [Mac driver](../crates/anvl-elaborate/tests/hosted_llvm/driver.c)
still needs native execution on each architecture.

**Freestanding LLVM, December 13, 2026.** The [same validator](../examples/telemetry-validation/validator.anvl)
passed all 67,108,864 input tuples against an independent [C oracle](../crates/anvl-elaborate/tests/freestanding/host.py)
at both `-O0` and `-O2` on Windows x64 and Ubuntu x64. Clang 23.1.3 and
18.1.3 each produced 26 objects across 13 targets with no runtime imports.
The [cross-target checks](../crates/anvl-elaborate/tests/freestanding/targets.py) distinguish object
inspection from Linux user-mode QEMU execution on Arm64 and RISC-V 64.

The [board harness](../crates/anvl-elaborate/tests/freestanding/boards.py)
also ran 5,120 readings per board per level with Ubuntu LLVM 18 and QEMU 8.2.2.
The Cortex-M3 image used 572 and 300 bytes at the two levels, the RISC-V 32
image 692 and 302 bytes. Summed static frames were 140 and 24 bytes on Cortex-M3,
192 and 64 bytes on RISC-V 32. Figures include the driver and exclude ELF
container overhead. All four stack canaries survived. These are bounded
examples. No inference about physical deadlines, interrupts, energy, general
stack bounds or an LLVM-wide speedup follows. [Reproduction commands](../README.md#reproduce-the-portability-checks)
include the remaining execution gaps.

**Linux Arm64 object emission, December 13, 2026.** The opt-in
`native-arm64` feature emits Armv8-A ELF objects. The [C test driver](../crates/anvl-elaborate/tests/arm64/checked_pair.c)
ran two programs with QEMU's Cortex-A53 model at `none` and `speed`.
Each mode checked all 65,536 pairs of `u8` operands per program. Addition
produced 32,896 sums and 32,640 overflow panics. Guarded subtraction
produced 32,896 differences and 32,640 panics carrying the expected UTF-8
literal. This covers the complete input domain of these two programs.

The [full-system test](../crates/anvl-elaborate/tests/arm64/guest.py)
boots a Linux kernel without network adapters or shared drives. A
[test parent](../crates/anvl-elaborate/tests/arm64/guest.c) checks the real
worker's startup protocol, sandbox readiness, output and exit. Both modes
passed the quickstart and all ten telemetry cases with Cranelift and LLVM.
LLVM also passed four [mixed numeric and allocation cases](../crates/anvl-elaborate/tests/hosted_llvm/mixed.anvl)
per level. Run the [explicit emulator
commands](../README.md#five-minute-quickstart) to repeat these results.
Ordinary CLI tests do not boot a guest. Hardware execution, performance,
Arm64 standalone packaging and the general correctness of generated code
remain unverified.

**Ubuntu native linking restored, December 13, 2026.** The
[SDK manifest](../crates/anvl-native/src/shared/native-sdk.json) now pins
GCC `13.3.0-6ubuntu2~24.04.2`. The three updated files matched the contents
of the Ubuntu packages verified against the signed archive index. All twelve
SDK hashes matched on the host. A fresh [CLI comparison](../crates/anvl-elaborate/tests/cli.rs)
ran both native modes directly and returned 42 for the quickstart. The
[telemetry validator](../examples/telemetry-validation/validator.anvl)
also ran standalone with no compiler on its search path. It returned 0 at
the lower bound, 1 when invalid and 4 above the upper bound.

The [example runner](../examples/basics/run.py) with `--compare-native`
and `--compare-lowered` passed all 496 settled cases across 19 suites.
All 370 expected returns and panics matched across engines. The other 126
were expected rejections. Including provisional cases, 405 of 406 expected
executions reached native comparison and matched. The checker rejected
[function-value case 17](../examples/basics/fn_values/17_copy_function_value.anvl)
with `O4002` before execution. Substituting only the older `crtbeginT.o` in
an isolated check still blocked linking while the interpreters returned 42.

**Why it broke.** Ubuntu automatically updated GCC 13 from package revision
`24.04.1` to `24.04.2`. The driver, `crtbeginT.o` and `crtend.o` changed.
At compiler revision `166936e` the linker rejected `crtbeginT.o` because
its hash was `fe40abc9…` and the manifest required `42171a80…`. Previously
built tests failed three shared-function cases, two standalone cases,
fourteen native scalar cases and seven heap cases. A fresh
[build](../crates/anvl-native/build.rs) with mismatched pins disables native
linking and leaves the interpreters available. Use `--compare-native`
to require execution at both optimization levels.

Before the pin update, a read-only copy of the original GCC package files
restored all twelve matches in isolation. **All 30 targeted tests passed
both with that older SDK and directly on the updated host.** Neither run
skipped any of these tests. They included the quickstart,
16 [native scalar](../crates/anvl-native/tests/native_scalar.rs),
4 [function](../crates/anvl-native/tests/shared_function.rs),
7 [heap](../crates/anvl-native/tests/shared_heap.rs) and
2 [standalone](../crates/anvl-elaborate/tests/standalone.rs) tests.

The [native proposal](../experiments/native-backend-001/proposal.md) predates
the shared lowering. M3-001 has [admission checks](../crates/anvl-native/tests/admission.rs).
M3-002 and M3-003 have the lowering tests above. M3-004 has [heap tests](../crates/anvl-native/tests/shared_heap.rs).
These leave the production exits open. In particular, source debugging and
reproducible builds (M3-005), per-target SDK qualification (M3-006) and
optimization and validation evidence (M3-007) still need separate checks.

For §69, the verified-change CLI has a bounded record under M1C. The everyday
CLI has calculator and stats examples. The portable component work has the
M2 tests. The loopback demo uses a Rust host and leaves native persistence,
load and recovery open. The collections library only covers part of the
self-hosted toolchain. The remaining portfolio and both focused conformance
programs still need evidence for their full workloads.

## AI-native delivery

The [telemetry comparison](../README.md#see-which-callers-might-change)
now runs locally. Changing `>=` to `>` in `in_range` changes `main` from
0 to 4 at the lower bound. An invalid reading still returns 1 and an
interior reading still returns 0. The report labels possible direct callers
separately from observed results.

In a temporary [stats parser](../examples/stats/main.anvl) copy, raising
only the positive limit by one changed `[2147483648]` from an out-of-range
error to a successful result. The CLI identified `main` as a caller of
`integer`. The results for `[2147483647]` and `[-2147483649]` stayed the
same. One and four workers produced byte-identical reports.

**Next for agent tooling** — compare a diff and search with the same tools
plus `anvl impact` on fresh edits. Give reviewers the same time and hold back
inputs to score missed behavior changes and false alarms. Record review time
and token use.
Ordinary programs and fast feedback remain the development priorities.
Compare authoring views after the report works. Try an external model checker
on worker histories before designing simulation for concurrent applications.

These outcomes follow the [existing feature and experiment routes](feature-design-evidence-audit-2026.md#executable-trace-routes).
**Demonstrated** covers only the linked behavior. **Partial** has a working
piece and a named gap. **Planned** has an accepted direction. **Trial** is an
unselected comparison. **Deferred** needs a trigger. **Declined** is outside
the current direction. A closed task alone cannot promote a row.

| Outcome | Status | Evidence and limits | Next check or trigger |
| --- | --- | --- | --- |
| Review changed behavior · P03/B8 | Partial | [CLI tests](../crates/anvl-elaborate/tests/programs.rs) cover direct callers, inferred effects, contract edits, generic copy counts and observed results. A later failed case withholds the whole report. [Service tests](../crates/anvl-service/tests/protocol_service.rs) distinguish failed builds, real removals and undeclared I/O. | Measure review quality. Indirect targets, constant and type dependencies, permissions and remaining panic checks are open. Resolve the [schema](../spec/schemas/protocol-payloads-v2.schema.json) mismatch between effect names and hashes before claiming wire compatibility. |
| Checked source edits · P02/B8 | Demonstrated | The [service tests](../crates/anvl-service/tests/protocol_service.rs) cover one open document, checked anchors, external test approval, atomic apply and read-only replay. | Preserve rejection of stale edits, double application and substituted replay input when extending scope. |
| Human, hybrid and agent views · P09/B8 | Partial | [Bounded queries and typed holes](../crates/anvl-service/tests/protocol_service.rs) expose compiler facts. A unified editing and review experience is open. | Compare ordinary source, automatic annotations, structured edits and compact views. Keep one readable source, preserve comments and show the exact diff. Test stale context and ambiguous edits. |
| Agent and reviewer benefit · F34/B8 | Trial | The [original study](../experiments/agent-usability-001/results.json) recorded 63 vs 65 secure successes per 100. [Tool nonuse and grading defects](../experiments/agent-workflow-closure-001/README.md) limit inference. | On matched tasks measure secure completion, tool use, missed changes, false alarms, total tokens per verified change and human review time. Compare prompts and skills against no extra guidance. |
| Fast edit feedback · F32/B8 | Partial | [Resident compiler tests](../crates/anvl-elaborate/tests/source_functions.rs) compare reused function bodies with fresh checks and exercise changes to signatures, effects and offsets. [Worker parity](../crates/anvl-elaborate/tests/parallel.rs) covers deterministic compilation. Lowering and admission still run on every edit. | Compare [fresh and resident checks](../crates/anvl-elaborate/examples/recheck.rs) on valid and invalid edits. Measure diagnosis and rerun separately against the [300 ms rebuild and 1 s edit-to-run targets](../examples/basics/PERFORMANCE-GOALS.md). |
| Effect and contract checks · F24/B6 | Demonstrated | [Closed effect checks](../crates/anvl-type/tests/effect_contract_resource.rs) and [executable contracts](../crates/anvl-elaborate/tests/source_contracts.rs) cover bounded inference, rejection and runtime failure. | Preserve rejection of hidden I/O and the failing clause and evaluation order when lowering changes. |
| Project architecture rules · F18/F24/B9 | Partial | [Import visibility](../crates/anvl-resolve/tests/resolution.rs) and effect checks constrain programs. Projects still need a way to express allowed dependency directions. | Try a tooling rule on a real application. Reject a visible yet forbidden dependency and a new I/O call hidden by unchanged document-wide effects. Accept a legal neighboring change. |
| Restricted execution · F33/B7 | Demonstrated | [Grant checks](../crates/anvl-host/tests/contract.rs) and [worker tests](../crates/anvl-host/tests/worker_protocol.rs) cover the test echo capability, bounded execution and revocation. | Preserve committed effects, reject expired or revoked authority and keep cancellation distinct from exhaustion. Qualify OS isolation separately. |
| Agent identity and delegation · P02/P06/B7 | Partial | [Host grants](../crates/anvl-host/tests/contract.rs) bind an artifact. [Test approval](../crates/anvl-service/tests/protocol_service.rs) does not authenticate a real principal. | At the next action boundary, test principal and tenant changes, narrower delegation, budgets, revocation and lost replies. A proposer cannot authorize itself. |
| Trace conformance · P08/B10 | Trial | [Worker histories](../crates/anvl-host/tests/worker_protocol.rs) give a baseline. A temporary Python check at `166936e` matched 90 runs and rejected 288 altered copies. The check was not retained and [Spock](https://github.com/leostera/spock) was not run. | Compare an independent model, TLC and Spock on identical histories. Accept both legal race winners. Reject missing, duplicate, wrong-value and post-revocation effects even with the same final status. Retain the smallest failing input and compare cost. |
| Deterministic simulation · F25–F27/B5 | Deferred | [Scripted host calls](../crates/anvl-runtime/tests/live_dispatch.rs) exercise callbacks. The [scheduling comparison](../experiments/memory-model-001/concurrency-comparison-plan.md) remains open. | When a real concurrent consumer needs it, control time, randomness, scheduling, I/O and allocation failure. Replay a failing seed against an independent history and check real targets separately. |
| Independent semantic checks · F32/B10 | Demonstrated | [Fixed expectations and a read-to-take mutation](../crates/anvl-ssa/tests/independent_semantics.rs) check both interpreters. [Lean coverage](../spec/decisions/0037-bounded-mechanized-assurance-bridge.md) has seven scoped obligations. | Keep independent answers and reject meaningful mutants. Extend proofs only with an explicit statement, assumptions and correspondence to executable behavior. |
| Application regressions · F32/B10 | Partial | [CLI tests](../crates/anvl-elaborate/tests/programs.rs) cover signed endpoints, both just-outside errors and Windows newlines. They caught both widened limits and the [merged defect](feature-comparison-and-prospects-2026.md#idea-gap-review). [Runner regressions](../crates/anvl-elaborate/tests/testing_cli.rs) check that reversing the bank rejection order yields the shortest failing trace `FW`. | Compare merged-only testing with checking each parent as well. Keep the extra work only if it catches missed interactions or shortens diagnosis. Track [quality experiments](../experiments/process-018/quality-metrics.md) separately. |
| Predictable resource costs · F19/F33/B10 | Partial | [Affine flow](../crates/anvl-type/tests/affine_flow.rs) checks moves. [Storage policy](../spec/decisions/0023-profile-explicit-memory-architecture.md) excludes implicit collectors. These facts do not bound latency. | Compare equivalent checked workloads across supported targets. Report shipped bytes including adapters, startup, throughput, p95/p99, peak and steady memory, allocations and unsupported cases. |
| Bounded refinements · F24/B6 | Deferred | [Executable contracts](../spec/decisions/0026-bounded-closed-effects-contracts-resources.md) cover a restricted expression set. | When a real invariant repeatedly needs runtime checks, compare a bounded proof with the existing contract. Measure checking time and diagnostic quality. |
| General effect handlers · F24/B6 | Deferred | [Closed effects](../spec/decisions/0026-bounded-closed-effects-contracts-resources.md) remain the baseline. | Require an application where ordinary composition fails. Test cleanup, cancellation and authority before considering an extension. |
| Separate agent language · P09/B8 | Declined | [Common operations](../spec/decisions/0009-lifecycle-wide-agent-plane.md) support readable source. | Revisit only if compact views lose on verified changes without offsetting human review, safety or maintenance benefits. |
| Code Access Security on every call · F33/B7 | Declined | [Host mediation](../spec/decisions/0042-capability-sealed-restricted-host.md) checks protected operations. | Require a specific authority gap that scoped grants, static checks and isolation cannot cover. |
| Temporal logic in Core · P08/B10 | Declined | [Independent assurance](../spec/decisions/0037-bounded-mechanized-assurance-bridge.md) keeps proof tools outside ordinary execution. | Keep liveness, history, refinement mappings and probabilistic models in verification tools unless a consumer demonstrates a need for language semantics. |

The December 13, 2026 AI-native baseline at `166936e` covered 11 linked suites on
Ubuntu with the CLI enabled. It recorded 152 passes and four ignored cases
(three measurements and one historical probe). Recheck the current tree with
`pwsh -NoProfile -File tools/progress.ps1 -TestOutcomes` from the root
to run the linked evidence suites from both tables. The command leaves statuses unchanged. When
behavior changes, revise the affected row, its limits and next check here,
then review and regenerate with `pwsh -NoProfile -File tools/design-check.ps1 -RecordReview`.
Record regressions as well as advances. Tests cannot establish usability,
performance, production isolation or equivalence for all inputs.

### Additional ideas for agent tools

The [idea gap review](feature-comparison-and-prospects-2026.md#idea-gap-review)
adds three questions to ask of an agent's change. Can it conflict with another
passing edit? Can a wrong result satisfy the contract? Which input actually
supplied a reported value? The review gives examples and cheaper alternatives.
If a trial earns a place here, update its existing outcome or feature owner
and link back to the trial. The counts above cover the delivery table only.

## Roadmap audit

December 13, 2026 · [Original plan](#original-roadmap) · [19 agent outcomes](#ai-native-delivery) · [Live evidence](../PROGRESS.md)

**Build the smallest useful review loop around an ordinary program.** A reviewer
should be able to see what changed, run an example that distinguishes the two
versions and tell which targets ran. That gives the compiler, agent tools and
application work a common test. The remaining research questions have different
value. An unassessed feature earns time when a program needs it.

### What the audit caught

These are observations from disposable Ubuntu copies of `8261eb8`, with compiler
sources at `166936e`. The release CLI passed 45 settled probes, 11 programs and
all six small interpreter kernels. The temporary changes below were isolated
from the working tree. The recommendations remain open unless marked fixed.

| Priority | What happened | What would settle it |
| --- | --- | --- |
| Fixed · Protect settled results | Changing `sum_to(100)` to `sum_to(99)` produced 4950 instead of 5050. The [local scoreboard block](../scripts/check.ps1) returned success at 44/45. The [worker comparison used in CI](../.github/workflows/ci.yml) returned 1. Only the scoreboard block was exercised locally. | The local check now retains a settled failure from either corpus while printing both reports. [Runner and wrapper tests](../examples/basics/test_run.py) cover misses, simulated timeouts and provisional results. |
| Fixed · Make failures legible | In the [service](../crates/anvl-service/src/lib.rs), replacing `1` in `x + 1` with `false` produced a rejected, complete validation receipt. Its removed list included `program:effect:panic` and the interface count fell from one to zero. Replacing `1` with `2` kept both. Validation blocked the invalid edit. | [Regression tests](../crates/anvl-service/tests/protocol_service.rs) require a build reason and `comparison:unavailable` for syntax and type failures. Replacing `x + 1` with `x` reports a real removal. A build that succeeds but adds undeclared I/O still reports the addition and rejects the edit. |
| Fixed · Test behavior at the boundary | Raising only the positive [stats limit](../examples/stats/main.anvl) by one let `[2147483648]` succeed. The original stats test passed both versions. Lowered execution agreed with each version. | The [updated test](../crates/anvl-elaborate/tests/programs.rs) accepts both endpoints and requires `OutOfRange(1)` for `[2147483648]` and `OutOfRange(2)` for `[-2147483649]`. Widening either limit by one in isolation failed the corresponding check. |
| Before another agent comparison · Equal inputs | The [old benchmark checker](../crates/anvl-service/src/bin/anvl-benchmark-mcp.rs) accepted `module task` and rejected `module main` for a function returning 42. The CLI did the reverse. Three nested pairs of parentheses exceeded the old checker's limits. The [later pilot](../experiments/agent-workflow-closure-001/README.md) already switched the ordinary check for both arms. | Freeze the assigned module path and limits for both arms. Test valid, invalid and budget-limited variants before scoring. Keep the original results historical. |
| Before a speed claim · Name what ran | The [benchmark](../examples/basics/bench/bench.json) now builds both native modes. All 48 [Windows release cases](../examples/basics/bench/README.md#windows-x64-december-13-2026) matched across ANVL, Rust, C, Zig and Go. Warm-ups and measured answers are checked. | Use `--require-all` for comparisons. Keep the experimental LLVM measurements separate from Cranelift dev, and compare worker execution with equivalent controls before assigning costs to code generation. |
| Fixed here · Refresh order | After a temporary claim downgrade, `-Verify` detected drift. A direct `-Write` then paired the new input hash with the old 72/85 count. Full matrix validation caught it. | The [matrix](../tools/language_matrix.py) now records the exact inputs it parsed. [Dashboard tests](../tools/progress.tests.ps1) require stale reads and writes to fail and preserve the prior file. |

### Where to spend the next effort

1. **Keep M0–M2 working while removing an application limit.** The
   [LOG plan](../experiments/log-cli-001/plan.md) records a 16-record failure
   on cumulative `ValueElements`. This is historical evidence, separate from
   the six kernels above. Replay the small and 16-record cases under the same
   limits with independent expected output and malformed input. Identify
   the work that grows before considering more budget. Keep M3 work focused
   on a reproducible native route for the same programs.
2. **Test reuse before expanding M4.** The provisional `--std` brings source
   into one application module. Follow the existing R03/R07 plan with two
   separately authored applications importing the same number parser.
   Exercise privacy, a changed signature and an unaffected client. This gives
   dependency checks, diagnostics and incremental checking real consumers.
   Defer registry work until local reuse works. Stage 1 needs a reproducible
   compiler subset before M5 convergence is meaningful.
3. **Keep readable source and make extra detail optional.** In the
   [original agent study](../experiments/agent-workflow-closure-001/README.md),
   90 of 100 richer-workflow sessions used no tools. The
   [twelve-task comparison](../experiments/verified-change-001/review-packet.md)
   recorded 42 versus 2,137 median context bytes. These studies cannot
   establish productivity. Try one expandable explanation against a plain
   diff. In [telemetry](../examples/telemetry-validation/validator.anvl),
   switching `>=` to `>` in `in_range` changed `main(10,10,20,true,true)` from
   0 to 4. With `valid=false` both returned 1. This exercised a caller that
   the original edit inside `main` could never test. Measure missed changes,
   false alarms, actual use, review time and tokens per verified change.
   Drop default annotations if they add work without improving detection.
4. **Borrow the first five minutes from ADOPT0 now.** Have a new user run,
   break, diagnose, fix and rerun one sample. The current CLI prints 42 for
   quickstart without budget flags and gives `L1012` with a location for
   `300_u8`. The README now reflects the optional budget. Measure body,
   signature and invalid edits against cold answers before investing in
   caches. Follow [0052](../spec/decisions/0052-build-modes-and-cache-correctness.md)
   for recomputation and retained checks. COMP0 needs matched tasks before
   public claims.

### What to narrow, defer or decline

| Decision | Tradeoff and point to revisit |
| --- | --- |
| Keep closed effects, contracts, checked edits and explicit grants | They catch specific mistakes. A document-wide effect set can hide a new effect in one function. Compare changed functions and enforce import direction in tooling. Test delegation, revocation and budgets at real host actions. Decline a permission check on every pure call. [Microsoft's CAS history](https://learn.microsoft.com/en-us/dotnet/core/compatibility/core-libraries/5.0/code-access-security-apis-obsolete) also illustrates why callable APIs alone cannot establish enforcement. |
| Trial trace conformance outside Core | [Spock](https://github.com/leostera/spock) documents checking logged steps. Compare it with an independent state machine and TLC on the same bounded worker histories. Keep the smallest tool that accepts legal races, rejects planted violations and gives an actionable first difference. No tool speed comparison was run. Full simulation needs a concurrent consumer. Keep temporal and probabilistic logic out of everyday syntax. |
| Decline a second agent language and a bootstrap rewrite | Two syntaxes multiply round-trip and review obligations. A rewrite spends the budget for ordinary programs. The editor analogy is unreliable. [VS Code's text model](https://github.com/microsoft/vscode/blob/main/src/vs/editor/common/model/textModel.ts) is TypeScript. Use ANVL's own checked workloads to compare rebuild time, shipped bytes, memory and tail latency. |
| Defer broad new abstractions and ecosystem expansion | Require a repeated invariant before refinements and a concrete composition failure before general handlers. Keep M6 experiments bounded. Use one real foreign component before MIG0–3 expansion, one constrained deployment before LEAN0–1 budgets and two distinct successful workloads before DOM0 or a broad M7 preview. Preserve independent release review. |

## Idea gap review

December 13, 2026 · [Original roadmap](#original-roadmap) · [AI-native delivery](#ai-native-delivery) · [Existing roadmap audit](#roadmap-audit)

**The most useful new question is what happens when two agents are both right
in isolation.** Try four versions of one program on the same input. Two more
low-cost opportunities are to show a wrong answer that a contract allows and
to keep byte positions separate from character positions.

These are proposals. The first five have small observations from disposable
Ubuntu copies of `9458437` using a freshly built release CLI. The last four are
untested hypotheses. The experiments used synthetic data. No proposed tool,
library, grammar change or new permission was installed.

### 1. Catch behavior that appears only after a merge

**First trial · P02/P03, F34, B8/B10.** [Checked transactions](../spec/decisions/0034-bounded-semantic-transactions.md)
compare a candidate with a base. A clean text merge can hide an interaction
between a producer and a consumer. [Research on semantic merge conflicts](https://arxiv.org/abs/1802.06551)
motivates checking the combination. The trial below used concrete examples,
so it establishes only the observed cases.

In the [stats parser](../examples/stats/main.anvl), edit A gave carriage return
its own nondigit value, `-2`, leaving other nondigits at `-1`. Edit B independently
changed the caller's stop rule from `d < 0` to `d == -1`. Git merged the files
without a conflict. The original stats test passed on all five versions.

For each digit from 0 through 9, a one-row input must have count one and
minimum, maximum and sum equal to that digit. Each cell counts correct answers.

| Version | Unix newline | Windows newline | JSON array |
| --- | ---: | ---: | ---: |
| Base | 10/10 | 10/10 | 10/10 |
| A alone | 10/10 | 10/10 | 10/10 |
| B alone | 10/10 | 10/10 | 10/10 |
| A and B together | 10/10 | **0/10** | 10/10 |
| A with compatible stop rule `d <= -1` | 10/10 | 10/10 | 10/10 |

For `1\r\n`, the merge consumed `-2` as a digit, computing `1 × 10 − 2 = 8`.
The lowered comparison matched on all 150 runs, including the wrong ones.
This defect was deliberately introduced in the copies. The original program
returned 1.

**Follow-up.** With the [Windows-newline regression](../crates/anvl-elaborate/tests/programs.rs)
on the `a1156b8` baseline, the base, each individual edit and the compatible
pair passed. Only the incompatible merge failed, reporting 8 where 1 was expected.

**Next comparison.** For parallel
changes to a producer and its caller, try a read-only report with one input and
the four results. Compare it with testing the merged version alone. Include
an intentional joint change, a compatible pair and a defect already present
in one branch. Keep the extra runs only if they expose missed interactions
or reduce diagnosis time. A new outcome alone cannot decide intent.

### 2. Ask what wrong answer a contract still permits

**Try in review · F24, B6/B10.** The [contract probe](../examples/basics/contracts/05_ensures_result_true.anvl)
checks that `max` returns at least each argument. Replacing its body with
`70002_u32` still satisfied both conditions on the two calls. Their sum became
140004 instead of 140001. The independent expected answer catches the defect.
Adding `ensures result == a || result == b;` in a copy kept the original result
and rejected the substitute at the third postcondition.

Borrow [IronSpec's idea of testing specifications](https://www.usenix.org/conference/osdi24/presentation/goldweber).
For small finite cases, let a reviewer ask for a second permitted answer
before accepting an agent-written contract. Show the witness, then let the
author decide whether the freedom is intentional. Include a function that
may legitimately return any value in a range. Stop at examples if the tool
mostly flags valid choices. Finding no witness within a budget proves nothing
about the remaining inputs.

### 3. Make mixed text units hard to pass by accident

**Try as a library · F05/F16, B2.** The [text tests](../crates/anvl-elaborate/tests/source_text_queries.rs)
already distinguish byte length and Unicode scalar count. Both use `usize`.
Using either length of `xy` as a scalar index into `xybc` found `b`. Using the
byte length of `aé` in `aébc` found `c`, still in bounds. The scalar count found
`b`. A wrapper expecting a `Scalars` record accepted the scalar case and
rejected a `Bytes` record with `T3001`.

Compare clearly named conversions, as in [Ropey's byte and character APIs](https://docs.rs/ropey/latest/ropey/struct.Rope.html),
with distinct records in a parser and an editor adapter. Records prevent
accidental interchange but cannot validate an incorrectly constructed value.
Keep them only where they reduce mistakes without scattering conversions.
There is no need to start with a general units system.

### 4. Follow one result back to the input that supplied it

**Prototype on demand · F32/F34, B8.** A diff can be empty while a different
row supplies an answer. In stats, changing the minimum comparison from `<`
to `<=` left every displayed field unchanged for `[-4,9,-4]`. A temporary
field recording the row at each minimum write showed the origin move from
index 0 to 2. For `[3,1,2]` both selected index 1.

Try selecting `min` and revealing its last write, the contributing input span
and the comparison that kept or replaced it. [Whyline](https://www.cs.cmu.edu/~NatProg/whyline.html)
offers a precedent for asking about an observed output. Start with one
interpreter run, bounded history and an explicit incomplete answer. Prefer
temporary logging if it answers as accurately and quickly. Do not retain raw
inputs by default.

### 5. Explain which layer stopped an input

**Document first · F30/F33, B7/B10.** Which limit matters for this program
on this route? The CLI and [loopback server](../crates/anvl-elaborate/src/bin/anvl/serve.rs)
both returned a sum of 1 for `[1]` padded with spaces to 4,095 and 4,096 bytes.
At 4,097 bytes the CLI reached stats and returned `DataError::TooLarge`.
HTTP returned 413 before the program ran.

Try a short explanation showing the active transport limit, whether the
program started, and the failing layer. Keep unknown application limits
explicit. Expand beyond examples only if users can locate the responsible
layer more reliably than with ordinary diagnostics.

### Four ideas to hold for a real consumer

| Opportunity and existing home | Specific gap and first comparison | When to stop |
| --- | --- | --- |
| Checked joins for reports · F04/F30, B2 | The [map](../library/map.anvl) replaces duplicate keys. A report may require exactly one product per order line. Borrow [join validation](https://pandas.pydata.org/docs/reference/api/pandas.merge.html) and check missing keys too. Orders A,A,B should retain three rows against catalog A,B. Reject missing B and duplicate A before publishing a total. | Keep a local helper if the extra indexing or diagnostics serve just one report. |
| Output writers that know the destination · F05/F30, B2/B7 | A [string builder](../library/string_builder.anvl) accepts text without knowing whether it becomes JSON or an HTML label. Compare a plain escape helper with separate writers using [contextual escaping](https://pkg.go.dev/html/template) as precedent. Round-trip quotes, Unicode and literal `&amp;` through independent readers. | Wait for two actual destinations. Drop the abstraction if it fails to prevent wrong-context reuse or double encoding. |
| Check what an allowed output reveals · F24, B7 | The [log contract](../experiments/log-cli-001/plan.md#application-contract-log-001-acceptance-baseline-2026-09-06) ignores unknown fields. Vary only a valid synthetic tag. Compare public output, errors, exit and permitted write order. Plant an order change based on the tag while keeping the same effects. Also vary a real grouping key, which should change the report. | Keep this a paired regression. It cannot establish general [information-flow guarantees](https://www.cs.cornell.edu/courses/cs513/2004fa/MCinfo01.iflow_lecture_1.html) or cover timing. |
| Reproduce a private failure with invented data · F32/F34, B8/B10 | [Redacting diagnostics](../spec/decisions/0032-bounded-diagnostic-reports-and-verified-repair-claims.md) and shrinking an input can leave sensitive fragments. Try [generating a different input](https://www.microsoft.com/en-us/research/publication/better-bug-reporting-with-better-privacy/) locally from public examples. Require the same failure site and distinguishing behavior. Include a different cause with the same error code. | Abstain on ambiguity or leaked synthetic markers. Keep manual fixtures if cheaper. No automatic sharing or privacy guarantee. |

### How these gaps were selected

I looked for a missing user decision or experiment in the [guide](../anvl_unified_development_guide_v0_4.md),
accepted decisions, [365 questions](language-matrix/SUBFEATURES.md), [agent research](ai-native-positioning-2025-2026.json),
[historical concepts](historical-concepts-2026.json), [recovered ideas](recovered-ideas-portfolio-2026.json),
experiments and implementation. These are gaps in the reviewed plan, with
precedents elsewhere. Evidence of an existing equivalent should fold the
proposal into that work.

For example, asking an agent for an example that distinguishes two possible
intentions is already in RI-VERSION-SPACES and RX-HUMAN-AGENT-AUGMENT.
Ordinary mutation testing, time-zone handling and reusable modules also have
existing owners. The proposals above reuse the [feature and experiment routes](feature-design-evidence-audit-2026.md#executable-trace-routes).
Revisit each when its example recurs or a cheaper control settles it.

## Current comparative campaign — 2026-10-03

The [expanded campaign](../experiments/process-018/comparative-research-campaign.md)
is active; the completed September scope below is historical, not closure of
62 comparators by 365 questions. Checkpoint 002 reviews
[68 Rust questions](../experiments/process-018/rust-basics-review-002.json),
[56 JavaScript/TypeScript questions](../experiments/process-018/js-ts-basics-review-002.json)
and [68 ANVL questions](../experiments/process-018/anvl-basics-audit-002.json).
Source reviews include inherited claims, exact provider/configuration limits and
investigated unknowns. They do not qualify runtimes or adopt more features.

The preregistered [loop-transfer probe](../experiments/process-018/control-flow-probe-002.json)
has [executed, separately reviewed results](../experiments/process-018/control-flow-results-002.json):
a bottom-tested Python construction matches four simple do/while traces but
changes both tested `continue` traces; a first-flag construction matches all six.
This is a bounded correctness result, not a universal translation or speed claim.
At B1 source lowering and B8 agent rewrites, retain independent condition/body
event traces and abrupt-transfer negative controls before claiming a rewrite
preserves behavior. Extend to the consumer's binding, cleanup and ownership
contract; no new ANVL loop syntax or parallel implementation queue follows.

The ANVL audit corrects exact source/layer boundaries and recognizes only the
existing authenticated Copy stream-match and full-record reconstruction slices.
Its unassessed cells remain unassessed; reading tests does not execute them.

Checkpoint 003 adds [Python collections and remaining basics](../experiments/process-018/python-collections-review-003.json),
[JavaScript/TypeScript products and collections](../experiments/process-018/js-ts-collections-review-003.json)
and [Go basics through collections](../experiments/process-018/go-basics-review-003.json).
At B2/B3/B5 and existing LOG consumers, compare identical results, ties, callback
failures, aliasing and retained memory before choosing mutable, copied, persistent
or lazy containers. Insertion bounds are not exact membership; source typing is
not runtime validation; in-place operations need not be allocation-free. These
are documented alternatives and falsifiers, not newly executed ANVL capabilities.

The [six-concept historical reconciliation](../experiments/process-018/historical-assurance-review-003.json)
keeps B6/B8/B10 and recovery consumers honest about their guarantees: safe quarantine
is not restored operation; snapshot recomputation is not incremental assumption
maintenance; each artifact has its own checking boundary and trusted base.
Existing contrary results and literal oracles are reused, not rerun or promoted
to universal proofs. Any broader recovery, analysis or proof guarantee retains
its existing decision gate. The other historical and cross-cutting units remain open.

Checkpoint 004's [Python](../experiments/process-018/python-text-numeric-review-004.json),
[JavaScript/TypeScript](../experiments/process-018/js-ts-text-numeric-review-004.json)
and [Rust/Go](../experiments/process-018/rust-go-text-numeric-review-004.json)
packets compare exact F05/F06 text/numeric contracts. For B2's next real library
consumer, compare byte/scalar/grapheme indices, malformed-input policy, data
versions and allocation before selecting an API. For F06, distinguish checked,
wrapping and saturating arithmetic from storage conversion, clipping after
overflow or wider-number workarounds. Share independent edge fixtures across
candidate implementations; documented availability is not measured superiority.

The [ANVL audit](../experiments/process-018/anvl-text-numeric-audit-004.json)
recognizes bounded shifts and LOG's strict unsigned decimal conversion without
claiming a general standard library. Signed/float runtime operators remain
distinct from source-lowering support. Existing malformed UTF-8, overflow and
output-capacity fixtures are reusable; their inspection does not renew execution.

The [compiler-history review](../experiments/process-018/historical-compiler-review-004.json)
keeps the attribute-grammar experiment at the existing incremental-semantic
consumer: compare with full recomputation after edits and reject stale facts.
Circularity needs justified convergence, not blanket rejection. Specialization
stays deferred to M4/M5 after translation validation; compare total costs and
observable effects against ordinary constants and conventional lowering. Neither
history nor successful source review authorizes a compiler rewrite.

Checkpoint 005 compares F01/F02 in [C/C++](../experiments/process-018/c-cpp-control-review-005.json),
[Java/C#](../experiments/process-018/java-csharp-control-review-005.json) and
[Swift/Kotlin](../experiments/process-018/swift-kotlin-control-review-005.json).
For B1/B8, preserve evaluation and transfer traces, initialization/failure timing,
cleanup and exact compiler-mode guarantees. A tail-call optimization is not a
bounded-stack contract; a documented illustrative rewrite is not an independent
oracle. Compare old-state argument evaluation before committing next-state updates.
Existing probes keep their original language/target scope; these packets add no
new runtime qualification or source syntax.

The [callable audit](../experiments/process-018/anvl-callables-audit-005.json)
routes F07-F09 to existing B3/B4/B5/B6/B8 gates. Function notation, private LOG
selection/fold steps and profile-specific read events do not establish general
callable/sequence APIs. Reuse direct functions, explicit state and options records;
before an extension, test invocation count versus capability, invalid escape,
unequal-stream demand, early cleanup and once-only argument order.

The [interface/documentation history review](../experiments/process-018/historical-interfaces-review-005.json)
retains B4's behavioral-substitution controls and B8/P09's measured view comparison.
Typed interfaces can admit wrong behavior; mechanically current views can contain
wrong explanations. Keep positive clients and independent fault oracles, including
stale or misleading views. No new module framework or literate toolchain is selected.

Checkpoint 006 extends representation and collection comparisons through
[C/C++](../experiments/process-018/c-cpp-collections-review-006.json),
[Java/C#](../experiments/process-018/java-csharp-collections-review-006.json) and
[Swift/Kotlin](../experiments/process-018/swift-kotlin-collections-review-006.json).
B2/B5 and LOG consumers must preserve ownership, aliasing, duplicate survivors,
ordering preconditions, callback effects and failure state when substituting
containers or algorithms. A sort's final values do not establish allocation,
stability or rollback; a view is not necessarily an independent copy. Keep exact
provider/version limits and unknowns in the linked owners. No new runtime result
or dependency adoption follows from these documentary comparisons.

The [33-question ANVL abstraction audit](../experiments/process-018/anvl-abstraction-audit-006.json)
recognizes already-witnessed record construction and Copy composition while
keeping public opaque APIs, traits, dynamic dispatch and plugin lifecycle separate.
At B4/B9, qualify admitted public interfaces and both valid clients and forbidden
access before claiming a replaceable ANVL library. Record/value composition does
not select inheritance, a method lookup policy or an allocation model.

The [view and authority history review](../experiments/process-018/historical-views-authority-review-006.json)
adds two controls to existing M1E-003/MIG/B8 and M7/B9 consumers. A view updater
needs an explicit policy and valid edits that must succeed: conditional round-trip
laws alone can pass vacuously for a reject-all implementation. Current source
patch transactions are not a general lens. Authority records likewise need their
trusted authentication boundary; public content hashes do not grant permission.
Current service grants are root-only, so rejected parent/attenuation fields do not
prove working delegation. A future delegation comparison needs positive narrowed
grants alongside widening, replay and stale-epoch failures. Existing dispositions
and owner approval gates remain unchanged.

Checkpoint 007 adds [ANVL's type/module audit](../experiments/process-018/anvl-types-modules-audit-007.json)
and [fixpoint/namespace history](../experiments/process-018/historical-rules-namespaces-review-007.json).
Its text/numeric packets cover [C/C++](../experiments/process-018/c-cpp-text-numeric-review-007.json),
[Java/C#](../experiments/process-018/java-csharp-text-numeric-review-007.json) and
[Swift/Kotlin](../experiments/process-018/swift-kotlin-text-numeric-review-007.json).
B2/LOG should freeze encoding validity, index units, normalization, locale/data
version and decoder consumption separately. Numeric probes must distinguish
overflow modes, shift-count rules, rounding, finite checks and estimator/empty
input policy. A supplied regex, big-number or SIMD API does not guarantee a
bounded whole operation, recoverable exhaustion or identical target behavior.
Compare these provider paths with the existing explicit scanner/checked scalar
baseline under B6/B7/B9/B10; source availability is not provider admission or a
performance result. Receipts retain investigated gaps and specific next checks.

B4/B9 should first qualify actual generic source reuse and independent public
clients. Checker substitution is not source specialization; structural tuples
are not structural records, affine use is not exactly-once use, and checked
contracts are not general refinement types or proof terms. The accepted Core-0
generalization/trait restrictions are recorded, not reopened by this research.

For M1E-003/M7, the current finite Rust resolver/effect worklists remain the
baseline against a possible declarative engine. Require literal closure sets,
deletion/recomputation agreement, explicit negation and growth limits; a least
fixpoint theorem alone does not guarantee bounded execution. M7/B8/B9 and FORGE
compare immutable manifests with scoped namespace views only at a real consumer.
Check shared versus copied groups and provider shadowing; successful authorized
access, denied new lookup and revocation of already-open handles are distinct
obligations. Neither a path nor a file protocol supplies authority. These are
proposed discriminating controls, not new runtime or OS implementation claims.

Checkpoint 008 adds [ANVL's resource/memory audit](../experiments/process-018/anvl-resources-memory-audit-008.json)
and [recovery/design-aging review](../experiments/process-018/historical-recovery-aging-review-008.json).
The callable/iteration packets cover [C/C++](../experiments/process-018/c-cpp-callables-iteration-review-008.json),
[Java/C#](../experiments/process-018/java-csharp-callables-iteration-review-008.json) and
[Swift/Kotlin](../experiments/process-018/swift-kotlin-callables-iteration-review-008.json).
B3/B6/LOG should distinguish function values, closure escape, once-callable
contracts, lazy evaluation and suspended production. A lazy pipeline is not
automatically fused, and stopping iteration does not necessarily close its
producer. Reuse existing B3/B6 controls for order, partial consumption and cleanup;
provider availability, cancellation and target support stay explicit.

B5/B7 keep ordinary owned values and second-class access as the control.
Built-in deterministic affine drops are specified; user destructors, async cleanup,
managed storage and general FFI remain separate gates. Memory retention, stable
addresses, representation layout and resource release need different observations.
Private native experiments do not qualify public source layout or freestanding
support. New mechanisms must earn their cost against the current consumer baseline.

M6/M7 recovery work must name the failure domain, durable-state owner, external
effect oracle and escalation path before comparing smaller restarts. Test useful
recovery as well as lost acknowledgements, repeated faults and escaped resources;
restart alone does not establish state repair or exactly-once external effects.
M7/ADOPT0 design renewal instead concerns compatible evolution and maintainability:
reuse the release/migration gate, verify old clients and update existing owners.
It is not a recommendation to schedule process restarts or create duplicate docs.

Checkpoint 009 adds abstraction/dispatch packets for
[C/C++](../experiments/process-018/c-cpp-abstraction-dispatch-review-009.json),
[Java/C#](../experiments/process-018/java-csharp-abstraction-dispatch-review-009.json) and
[Swift/Kotlin](../experiments/process-018/swift-kotlin-abstraction-dispatch-review-009.json).
B4 should distinguish a usable interface from behavioral substitutability, and
B7/B9 should distinguish binary compatibility from safe live replacement. Compare
explicit state/free functions and adapters before adding richer dispatch; test
conflicting implementations, changed providers, retained values and active calls.
These are existing consumer obligations, not an approved object or plugin system.

The [failure/concurrency audit](../experiments/process-018/anvl-failure-concurrency-audit-009.json)
separates closed effects and graph-level contracts from source elaboration, which
still rejects contract-bearing functions (still true at a7f55af). B6 keeps that source gate explicit.
Bounded service capabilities, consumed approval IDs and client-assisted resync do
not implement general source capabilities, durable workflows or self-stabilization.
The [transactions/coordination review](../experiments/process-018/historical-transactions-coordination-review-009.json)
routes B8/B9/M6/M7 to effect-aware recovery, independent acceptance oracles and
replayable evidence whose authority survives deletion of speculative scratch work.
It completes review of the 19-concept historical register only when accepted in
the ledger; the broader recovered-ideas portfolio remains a separate open lane.

Checkpoint 010 adds type/module reviews for
[C/C++](../experiments/process-018/c-cpp-types-modules-review-010.json) and
[Java/C#](../experiments/process-018/java-csharp-types-modules-review-010.json),
plus [Ada/SPARK and Eiffel basics](../experiments/process-018/ada-eiffel-basics-review-010.json).
B1/B4/B9 must distinguish native mechanisms, documented encodings and external
checkers: inference scope, generic constraints and nullability do not imply dependent
proofs or exactly-once resources. Check configuration, separate-client compatibility
and literal sequencing/transfer controls remain prerequisites, not optional footnotes.

The [ANVL compile/library audit](../experiments/process-018/anvl-compile-library-audit-010.json)
makes the same distinctions locally. LOG JSON and typed stream replay are bounded
application support; broad host libraries and live dispatch remain separate work.
Reuse LOG/B2/B7's codec, committed-byte, denial and resource probes before promoting
a reusable library. A bootstrap dependency is not a source API.

The [recovered abstraction/protocol review](../experiments/process-018/recovered-abstraction-protocols-review-010.json)
sharpens existing B4/B5/B6/B9 and M6/M7 comparisons. Representation hiding must preserve
behavior and visible costs across two real implementations. Static protocol states
must handle aliases, joins and error outcomes while retaining runtime external-state
validation. Private-region effect masking must not erase grants, allocation charges
or resource failures. These are falsifiers for existing trials, not three new
implementations, new semantic approvals or closure of the wider recovered portfolio.

Checkpoint 011 adds resource/interop reviews for
[C/C++](../experiments/process-018/c-cpp-resource-interop-review-011.json) and
[Java/C#](../experiments/process-018/java-csharp-resource-interop-review-011.json),
plus [Common Lisp and Scheme basics](../experiments/process-018/lisp-scheme-basics-review-011.json).
B3/B5/B6/B9 must test callback lifetime, cancellation and cleanup separately from
memory ownership. A cooperative reader/writer lock is useful dynamic exclusion,
not static exclusive borrowing. Normal-completion clauses are not unconditional
cleanup; reusable continuations require re-entry and repeated-effect controls.

The [ANVL delivery/AI audit](../experiments/process-018/anvl-delivery-ai-audit-011.json)
finishes the 365-question documentary inventory. It preserves explicit gaps between
bootstrap tools and source APIs, bounded service methods and editor workflows,
syntax reuse and incremental semantic analysis. B8/B9 retain independent adapters,
identity-change negatives and actual consumer costs before stronger claims.

The [linear/region/refinement review](../experiments/process-018/recovered-resources-refinements-review-011.json)
sharpens existing B4/B5/B6/B10 and M6 resource/type trials. Compare affine disposal
with opt-in linear obligations, region retention with explicit arenas and tracing,
and finite refinements with nominal/runtime checks and solver-backed alternatives.
Dropped obligations, foreign aliases, short-lived values in old regions, unsupported
relations and higher-order checker growth are discriminators. Reuse the existing
RX memory and typed-temporal trials; no implementation or semantic adoption follows.

Checkpoint 012 covers failure, effect, concurrency and recovery questions in
[C/C++](../experiments/process-018/c-cpp-failure-concurrency-review-012.json) and
[Java/C#](../experiments/process-018/java-csharp-failure-concurrency-review-012.json),
plus [Racket and Clojure basics](../experiments/process-018/racket-clojure-basics-review-012.json).
B5/B6/B9 compare actual child termination with cancellation or wait timeout,
bounded waiting with queue dropping, and durable replay with independently
observed external effects. Provider availability, preview APIs and checker
assumptions remain explicit; none implies rollback or exactly-once effects.
B1/B3/B6 retain separate evaluation, escape, cleanup and lazy-demand traces.
A documented post-test construction does not settle contradictory provider
documentation; a lazy result does not imply one body effect per consumed value.
Unknown loop-proof mechanisms remain questions, not absence or proof claims.

The [protocol/incremental/specialization review](../experiments/process-018/recovered-protocol-incremental-supercompilation-review-012.json)
sharpens the existing B5/B8/B10 and RX comparisons. Compare runtime validation,
typestate and session APIs using the same service histories; keep local protocol
safety separate from remote completion. Charge dependency-maintenance and retained
state when comparing incremental analysis with full recomputation. Compare bounded
specialization with ordinary optimization and simpler partial evaluation only
after the existing validation/provenance gates. These are candidate tests, not
new ANVL mechanisms. The inaccessible 1981 attribute-evaluation paper remains
explicitly distinguished from the inspected 1986 successor.

Checkpoint 013's [C/C++](../experiments/process-018/c-cpp-metaprogramming-tooling-review-013.json)
and [Java/C#](../experiments/process-018/java-csharp-metaprogramming-tooling-review-013.json)
tooling comparisons keep B6/B8/B9/B10 guarantees separate: token substitution,
typed staging and external generation; metadata reflection and unrestricted
introspection; dependency locks, artifact integrity and reproducible output.
Compiler plugins and build processors require an explicit authority boundary.
Use denied-access, stale-cache and divergent-artifact controls before claiming
hermetic or reproducible builds. Invalidation covers recorded inputs; a cache
can miss a newly appearing header or an excluded system dependency. Machine
diagnostics need checked identity and location units, not merely a JSON format.
Instrumentation costs and shrinking support remain separate from native
performance, complete defect detection and proof.

The [Racket/Clojure data and collection review](../experiments/process-018/racket-clojure-data-collections-review-013.json)
feeds B1/B2/B3/B5 and LOG. Distinguish construction, runtime validation and
static coverage, then compare retained views, immutable snapshots and scoped
mutation against the consumer's actual workload. Persistent vectors need not
be contiguous; small views can retain large backing stores. Repeated elements,
deleted iterator positions, transient aliases and repeated matching/key
callbacks need independent negative cases. Compare sorting, selection and
ordered lookup using explicit duplicate-key, NaN, failure and workspace
contracts. An algorithm name or an in-place API does not establish memory
bounds, stable ordering, callback rollback or provider-wide correctness.
Keep the current fixed-buffer/streaming baseline until a measured alternative
meets the existing consumer gate; these findings do not adopt new ANVL APIs.

The [staging, certification and dataflow review](../experiments/process-018/recovered-staging-certification-dataflow-review-013.json)
sharpens the existing B4/B5/B6/B9/B10 and RX comparisons. Staging needs explicit
capture and closedness controls: the inspected later MetaML account identifies
both an implementation anomaly and an early typing-rule failure. Safety-policy
admission and faithful translation are separate obligations; a type-safe program
with the wrong result is a useful discriminator. Data dependencies expose possible
parallelism without settling effect order, retained state or scheduling cost.
Keep ordinary functions, external generation and current control-flow SSA as
baselines. Requalify current native evidence before stronger native claims; no
new staging semantics, certificate contract or execution model is adopted.
The receipt distinguishes the inaccessible 1997 staging original from the
inspected 1999 thesis, and the 1974 dataflow lineage from its 1975 revised report.

Checkpoint 014's [C/C++](../experiments/process-018/c-cpp-library-review-014.json)
and [Java/C# library reviews](../experiments/process-018/java-csharp-library-review-014.json)
sharpens B4/B6/B8/B9 and LOG/FORGE handoffs. A database interface is not an
installed driver; stream completion is not full-message validation; cancellation
is not rollback. Compare serial bounded I/O and authoritative rescans with
buffering, pooling and watch invalidations only under explicit resource and
failure contracts. Include stderr backpressure, stalled bodies after headers,
watch overflow, symlinked extraction paths, cross-origin custom headers and
interrupted transactions. Distinguish namespace-atomic replacement from crash
durability, and telemetry instruments from bounded cardinality/export policy.
Named runtime, package, native-provider and data versions remain prerequisites
for any later operational qualification; documentary APIs do not establish it.
Historical HTTP-server documentation, an archived C metrics provider and an
unqualified C subcommand-dispatch protocol remain explicit partial evidence,
not current provider recommendations. Shared C APIs were researched once for
both C and C++, while their language/library layers remain distinct.

The [Racket/Clojure text and numeric review](../experiments/process-018/racket-clojure-text-numeric-review-014.json)
feeds B2/B6/B7/B10 and LOG's existing boundaries. Distinguish bytes, code units,
scalars and graphemes; successful decoding is not necessarily strict validation
or complete input consumption. Freeze encoding, normalization, locale/provider
data and index units before comparing alternatives. Checked, promoting,
wrapping and saturating arithmetic are different contracts; decimal scale is
not precision, and SIMD availability is not measured acceleration. Keep the
current bounded baseline until a consumer needs a different policy and its
independent boundary cases pass. Empty aggregates, malformed text, trailing
encoded data, overflow and target-dependent behavior are rejection controls.
Two Racket numerical questions remain investigated unknowns, not absence claims.

The [testing and verification review](../experiments/process-018/recovered-testing-verification-review-014.json)
feeds the existing B10 and RX protocol/compiler/evaluator comparisons. Separate
depth-limited traces, exhaustive finite models and implementation proofs. A
constructed cleanup path does not establish progress under every schedule;
fairness, atomicity, model-code correspondence and unexplored frontiers need
explicit treatment. Mutation equivalence depends on the declared observations,
including resources when relevant. Metamorphic agreement needs valid
preconditions, non-vacuous examples and a known-wrong control. Reuse existing
tests and fault campaigns; compare unique detections against total execution
and review cost before adding machinery. The receipt distinguishes the
unavailable Application paper from the separately inspected 1998 report.

The delivery/AI-tooling packets for
[C/C++](../experiments/process-018/c-cpp-delivery-ai-review-015.json) and
[Java/C#](../experiments/process-018/java-csharp-delivery-ai-review-015.json)
feed existing B7/B8/B9 and native/FORGE consumers. Treat native AOT, portable
bytecode, interpretation, Wasm and GPU execution as separate deployment contracts.
Use one real target and equivalent observations to measure artifact dependencies,
cold start, memory, build cost and host-boundary failures. A language label alone
does not establish supported targets, static portability or a safe embeddable ABI.
For agent tooling, separate semantic selection, versioned text edits, grants,
bounded context, reproducible inputs and measured task outcomes. Test wrong-target
edits that still type-check, missing context, stale versions, denied effects and
changed external inputs. IDE restart commands are not tested bounded recovery;
benchmarks on particular repositories and models are not language-wide AI advantage.
No provider, runtime, dependency or semantic change is selected by these packets.

The [Racket/Clojure callable and iteration review](../experiments/process-018/racket-clojure-callables-iteration-review-015.json)
feeds existing B3/B6 and LOG callback, call-interface and resource consumers.
Distinguish a reusable closure, runtime at-most-once wrapper and static affine
callable; discarding one does not establish exactly-once execution. Compare
eager, lazy and fused pipelines with an independent value oracle and callback
event trace. Chunking, retried atomic updates and effect-changing fusion defeat
one-output/one-effect assumptions. Check escaped lazy values, early exit,
continuation re-entry and parked producers against explicit resource ownership;
channel close and generator suspension are not universal cancellation or cleanup.
Use omitted/present-nil keys and side-effecting defaults to discriminate call
conventions, retaining Clojure 1.12.4 versus rolling 1.13 boundaries (the packet's
pinned scope; on 2026-10-12 the [downloads page](https://clojure.org/releases/downloads)
lists stable 1.12.6 and development 1.13.0-alpha9, not re-reviewed here). The probes
are proposed, not run, and select no new ANVL semantics.

The [interaction/augmentation review](../experiments/process-018/recovered-interaction-augmentation-review-015.json)
feeds the existing RX-HUMAN-AGENT-AUGMENT and M1E-003/M1E-004 consumers.
Keep demonstrated-operation recording, structured query forms and inductive
candidate elimination separate. A visual constraint solution or example match
does not supply permission, unique intent or complete semantic validity.
Compare text, explicit structural commands and bounded candidate alternatives
with independent held-out behavior, stale/ambiguous inputs, accessibility,
review effort and representation costs. Original Cornell tree authority differs
from ANVL's proposed source-preserving view; historical fictional scenarios
and classroom deployment are not contemporary productivity measurements.
The retained ANVL agent study still lacks human review and attributable
transaction benefit. These comparisons retain their gates and are not new
execution results or permission to introduce a mandatory visual environment.

The [Rust/Go callable and iteration review](../experiments/process-018/rust-go-callables-iteration-review-016.json)
feeds the same B3/B6 and LOG callback/ingestion comparisons. Distinguish consuming
callable types from runtime once guards and exactly-once external effects. Compare
ordinary loops, pull adapters, cancellation-aware producers and scoped generators
using ordered callback/cleanup traces, early exits, retained aliases and panic
configuration. Include retained memory and stop latency; source-level adapter
composition alone does not establish machine-code fusion. Options records and
builders remain alternatives to new call syntax under the existing B3/B7 gate.

The [Swift/Kotlin type and module review](../experiments/process-018/swift-kotlin-types-modules-review-016.json)
feeds B4's two-provider abstraction, B9/FORGE package evolution and B6's protocol
completion consumers. Compare nominal interfaces and ordinary tagged data first;
type-indexed encodings must reject wrong indices and remain usable by a second
provider. Session typing does not automatically establish alias exclusion,
cancellation cleanup or delivery. Qualify signature files, cyclic dependencies,
compiler versions and target ABI separately with upgrade/rollback clients.
Historical plans and experimental providers are not current platform guarantees.

The [Racket/Clojure abstraction and dispatch review](../experiments/process-018/racket-clojure-abstraction-dispatch-review-016.json)
feeds B3/B4/B5/B9's existing abstraction and provider boundaries. Compare explicit
state/functions, nominal objects, adapters, dictionaries and multimethods against
the same operation table. Exercise unrelated applicable extensions, effectful
getters and mutable objects held by immutable records. Distinguish signature
checks, runtime boundary contracts and sampled behavioral laws. Reloading a
namespace or replacing a delegate does not by itself migrate retained values,
active frames or a plugin ABI; those remain explicit B9/MIG0 obligations.

The [persistence/recovery review](../experiments/process-018/recovered-persistence-recovery-review-016.json)
reuses M1E-003's existing snapshot comparison and the later M7/RX database gates.
Keep in-memory history, uniform durable APIs, concurrency consistency and crash
recovery separate. Persistent roots must beat the single-snapshot/external-preimage
baseline including retention, locality and reclamation. Orthogonal persistence's
original explicit roots and commit operations challenge an ambient-write strawman;
ANVL still declines mandatory core persistence. Compare MVCC histories with an
independent serial-order oracle, accounting for aborts and old readers. Compare
WAL, shadow pages and append-only designs only after freezing the durable-write
fault model; bounded compensation logging is not a recovery-time guarantee under
endless faults or arbitrary corruption. These are consumer-owned proposed probes,
not newly executed experiments or feature approvals.

The [Rust/Go abstraction and dispatch review](../experiments/process-018/rust-go-abstraction-dispatch-review-017.json)
feeds B3/B6/B7/B9's existing dispatch, law and interop comparisons. Compare direct
calls, tagged switches, generic/interface dispatch and two-argument dispatch
against the same operation table. Distinguish unchecked laws, runtime wrappers
and proof-tool subsets with explicit assumptions. A stable ABI, an exact-build
plugin and an RPC protocol have different upgrade boundaries; none alone proves
safe replacement while callbacks or retained state are live. Preserve quiescence,
state handoff and version/rollback tests without introducing unsafe mismatch
execution outside an approved isolation boundary.

The [Swift/Kotlin resources and interop review](../experiments/process-018/swift-kotlin-resources-interop-review-017.json)
feeds B4/B6/B7/B9 and LOG/FORGE's existing resource boundaries. Compare explicit
acquire/use/release states with noncopyable values and scoped resource helpers;
test alias escape and release before the last use. Cancellation shielding has
API-specific visibility, and cooperative cancellation is not bounded completion.
Measure ARC/GC cycles and mixed-runtime retention separately from lexical cleanup;
process abort is outside ordinary cleanup guarantees. Foreign layouts, buffer
leases, callback lifetimes and target assumptions need independent witnesses;
ordinary atomic access does not establish device-MMIO correctness.

The [Racket/Clojure types and modules review](../experiments/process-018/racket-clojure-types-modules-review-017.json)
feeds B3/B4/B5/B6/B8/B9/B10's existing type, boundary and packaging consumers.
Compare annotated local inference, generalized inference and optional checking
using accepted/rejected cases plus inferred types; account for unchecked regions
and effects during namespace loading. Separate deep contracts, shallow checks
and proof terms with admitted assumptions. Fuel-bounded assertions and assumptions
answer different questions; a bounded search is not whole-program termination.
Session monitors need wrong-state, unlinked-channel and participant-count faults.
Module/interface comparisons must observe initialization order and effects, not
merely successful loading. These are proposed probes, not new runtime results.

The [data/query review](../experiments/process-018/recovered-data-query-review-017.json)
reuses M1E-003's existing comparisons and the later M7/ADOPT0 gates. Logical data
independence must preserve contract-defined observations across layout changes;
it is not an implemented relational engine. Compare incremental views against
complete recomputation, including duplicate contributors, batched changes, cold
rebuild and high churn. Separate valid time from known-as-of time only where
the workload requires both; historical facts never grant current authority.
Keep formal query grids, typed forms and example-guided synthesis distinct, with
hidden counterexamples and independently enforced access policy. The 1975 QBE
full-paper gap and the separate 1984/1987 TQuel scopes remain explicit. These
are proposed consumer-owned comparisons, not fresh execution or feature adoption.

The [Rust/Go types and modules review](../experiments/process-018/rust-go-types-modules-review-018.json)
feeds existing B3/B6/B9 and LOG/FORGE consumers. Compare explicit tagged data,
generic bounds and type-indexed witnesses using rejected bad clients, not syntax
alone. Track trusted proof assumptions and early endpoint drop separately from
protocol-state typing. Module name cycles, import cycles and initialization cycles
are different cases; compiler metadata is not a portable ABI. Retain ordinary
declarations unless a stronger mechanism earns its proof and maintenance cost.

The [Swift/Kotlin errors, effects and async review](../experiments/process-018/swift-kotlin-errors-effects-async-review-018.json)
feeds existing B6/M6 and LOG consumers. Compare typed results, exceptions, explicit
recovery protocols and scoped task APIs against literal failure/cleanup histories.
Error typing is not a full effect system; external handlers and verification tools
have their own scope. Test ignored cancellation, cleanup failure, continuation
misuse and detached work. First-party external coroutine libraries remain distinct
from both language semantics and bundled standard libraries.

The [Racket/Clojure resources and interop review](../experiments/process-018/racket-clojure-resources-interop-review-018.json)
feeds B3/B5/B6/B7/B9 and LOG. Compare affine access with cooperative locks, transient
edit sessions and native arenas using an independent allowed-access table. Check
cleanup re-entry, explicit break re-enabling, failure replacement and cancel-and-await
completion. Keep reference retention, immobility, collector eligibility and timely
release separate. Foreign callback lifetime needs native quiescence; unsafe API
permission does not validate layouts, signatures or escaped pointers. Device
transactions require a separate oracle from atomic synchronization.

The [recovered concurrency review](../experiments/process-018/recovered-concurrency-review-018.json)
reuses B5/M6/RX-CONCURRENCY-PORTFOLIO, the reactive-domain B7/B10 boundary and later M7.
Actor comparisons must distinguish delivery, mailbox position, processing, commit
and reply; cancellation does not undo external effects. CSP rendezvous must face
deadlock and starvation cases with the same acknowledgement contract as a buffered
queue. Synchronous logical traces require separate physical timing qualification.
Tuple matching needs an allowed-choice oracle, scoped authority and explicit crash
recovery; retain Linda's decline-as-core disposition. The inaccessible 1985 Linda
paper remains separate from the inspected 1987/1988 author report. These are
proposed comparisons, not fresh runtime results or feature approvals.

The [Rust/Go resources and interop review](../experiments/process-018/rust-go-resources-interop-review-019.json)
feeds existing B4/B6, B7/B9 and LOG consumers. Compare explicit fallible close,
scoped cleanup and bulk arenas against independent release/allocation ledgers.
Distinguish affine access from exact consumption, cancellation requests from joined
completion, and memory retention from timely release. Exercise leak/abort paths,
finalizer cycles, resurrection, callback quiescence and early unpinning. Keep
volatile device access separate from atomic synchronization and soft managed-heap
targets separate from whole-process limits. Provider and target boundaries remain
explicit; the suspending-cleanup contract is still unresolved.

The [Swift/Kotlin concurrency and tooling review](../experiments/process-018/swift-kotlin-concurrency-tooling-review-019.json)
feeds B6/M6, LOG recovery, B8 repair and B4/B9/FORGE. Compare actors, locks, channels
and transactional state with an independent operation/release ledger. Exercise
reentrancy, escaped aliases and repeated external effects. Workflow admission,
history replay, restart policy and migration preserve different things: verify
outcomes and migrated values independently. Compare generated bindings and clean
builds, and observe denied host actions. Macro checks, worker isolation and reflected
structure do not establish universal hygiene, bounded computation or containment.

The [Racket/Clojure errors, effects and async review](../experiments/process-018/racket-clojure-errors-effects-async-review-019.json)
feeds B4/B6/B7/B9 and LOG. Compare result propagation, exceptions, resumable recovery
and handler libraries against explicit failure-site and cleanup histories. Effect
inference and purity annotations require their own model and escape assumptions.
Exercise task cancellation during cleanup, unconsumed channel operations, detached
work and host-capability escape; successful cancellation requests do not prove
termination or rollback. The ten unresolved questions remain research gaps, not
claims that either language lacks the feature.

The [recovered distribution and runtime review](../experiments/process-018/recovered-distribution-runtime-review-019.json)
reuses B5/B7/B8/B9/B10, M6/M7 and Decision 0023. Distributed snapshots need in-flight
messages and a stated delivery model; a consistent cut is not automatically a safe
restore point. Lease expiry needs clock/restart assumptions and resource-enforced
fencing when stale workers can continue. Incremental collector step bounds depend
on roots, allocation and barriers, and are not physical deadline guarantees.
Microkernel comparisons must preserve the same authority and workload contracts
and count the whole trusted system. The four alternatives include independent
oracles, seeded faults, costs and falsifiers; they remain unrun and unapproved.

The [Rust/Go errors, effects and async review](../experiments/process-018/rust-go-errors-effects-async-review-020.json)
feeds B3/B4/B6/B7/B9 and LOG. Compare returned errors, causal chains, unwind
boundaries and explicit retry protocols with an independent failure/cleanup log.
Effect encodings, trusted proof subsets and capability-valued APIs do not establish
whole-program purity or removal of ambient authority. Distinguish cancellation
request, observation, resource release and joined completion; bound payloads and
blocked producers as well as queue length. Failure-site restarts and Go effect
polymorphism remain investigated gaps, not unsupported absence claims.

The [Swift/Kotlin library and platform review](../experiments/process-018/swift-kotlin-library-platform-review-020.json)
feeds LOG, B6/B8/B9/M6 and FORGE. Compare concrete file, transport, persistence and
observability APIs against independent byte, operation and release ledgers. Exercise
cross-filesystem replacement, watcher overflow, symlink escape, short I/O, abandoned
bodies, credential redirects and cancellation after peer commit. Atomic replacement
is not crash durability; cancellation is not rollback. Keep monotonic/civil clocks,
seeded/secure randomness and bounded metric labels distinct. Name platform, provider
and installation requirements. SwiftNIO's buffered-file API needs separate flush,
short-write and retained-buffer checks; its name does not establish a hard byte cap.

The [Racket/Clojure concurrency and tooling review](../experiments/process-018/racket-clojure-concurrency-tooling-review-020.json)
feeds B3/B6/B9, LOG and FORGE. Compare shared locks, copied messages and transactional
state against committed-state and effect histories, including escaped mutable aliases
and retries after external writes. Separate volatile restart from persisted history,
operation identity and versioned migration; neither implies self-stabilization.
Expansion checks need binding and denied-operation oracles, not only compilation
success. Typed placeholders may give useful feedback yet throw on execution;
approximate stacks are diagnostic aids, not complete semantic histories.

The [recovered extensibility and families review](../experiments/process-018/recovered-extensibility-families-review-020.json)
reuses B5-B10, M3/M6/M7 and the existing safe-extensibility and program-family
comparisons. Keep resource protection separate from policy, and memory confinement
separate from read confidentiality, host-call cancellation and availability.
Compare fixed defaults and ordinary configuration before adding scoped policy
interfaces; require two real variants before a shared family abstraction. Use
independent authority, lifetime and result oracles, measure whole-system costs,
and reject semantic drift or wider privilege. Historical prototype timings and
worked examples are not ANVL benefits. The inaccessible 1991 open-implementation
paper remains distinct from its inspected 1992 follow-up; proposed trials are unrun.

The [Rust/Go concurrency and tooling review](../experiments/process-018/rust-go-concurrency-tooling-review-021.json)
feeds existing B3/B4/B6/B7/B9 and LOG consumers. Compare locks/channels and explicit
join with actors or transactional state using independent lifecycle/effect traces.
Inject retries after external writes, ignored shutdown, mutable alias escape and
closed/full queues. Separate reconstruction, durable replay and bounded supervision
from a closure-and-convergence proof. Build confinement and static race exclusion
require their named opt-in tools and trusted subsets; counters are not wall-time
bounds. Keep staging, reflection, schema migration and executable behavior distinct.

The [Swift/Kotlin delivery and AI review](../experiments/process-018/swift-kotlin-delivery-ai-review-021.json)
feeds B7-B10, M1E and FORGE. Compare pinned clean builds with dependency resolution
and explicit host confinement; use independent input manifests, dependency bytes
and artifact hashes. Test stale indices, concurrent edits and partial writes against
hand-enumerated references and clean compilation. A rename proposal or undo group
is not an expected-state atomic transaction; offline resolution is not a complete
build sandbox. Keep SDK/host/runtime dependencies and target execution explicit.
AI comparisons need matched tasks, authority and total cost, not correctness scores
alone. Recovery and transaction guarantees remain open where no witness was found.

The [Racket/Clojure library and platform review](../experiments/process-018/racket-clojure-library-platform-review-021.json)
feeds B2/B3/B6, LOG and FORGE. Use independent byte/effect ledgers to distinguish
atomic visibility from crash durability, cancellation from rollback, and parser
acceptance from schema validity or a work bound. Qualify short I/O, cleanup errors,
TLS identity configuration, clock/entropy providers, database driver/engine identity
and unbounded metric-label retention at the consuming boundary. These are scoped
provider contracts and proposed checks, not executed ANVL library qualification.

The [AI/representation/control review](../experiments/process-018/recovered-ai-representation-control-review-021.json)
feeds M1E-003/M7/ADOPT0/COMP0 and the existing B7/B8 layered-agent comparison.
Keep premises, defaults, learned hints, authorization and observed effects distinct.
Compare ordinary checked tools and explicit notes before typed context or learned
guidance. Use independent outcome/effect fixtures, contradictory and stale premises,
near misses with changed identity constraints, costly applicability checks and
no-model ablations. Measure total setup, execution and review cost; reject permission
bypass or unverified generalization. Brooks's lower modules continue running even
when their outputs are suppressed: ANVL's final safety/authority checks must not
inherit that suppression mechanism. The original Mitchell full-text gap and the
separately inspected DeJong/Mooney critique remain explicit. These are unrun consumer
refinements, not a new agent platform, runtime result or semantic adoption.

The [progress ledger](../experiments/process-018/comparative-research-progress.json)
owns accepted packet status and remaining work, with validation recorded in the
[checkpoint receipt](../experiments/process-018/comparative-research-checkpoint-021.json).

## Completed campaign handoff — 2026-09-29

The finite [language-learning campaign](../experiments/process-018/language-campaign.md)
now has 50 screened records, ten decision-focused reviews, and reconciled 34
capabilities/nine prospects/fourteen dimensions/twelve interactions.
This is **research completion, not feature completion, release readiness or
exhaustive deep dives into every language**. Earlier dated checkpoint paragraphs
below retain what was known then; this section owns that September campaign's disposition.

### Development order, using existing owners

Keep the [LOG delivery sequence](../experiments/log-cli-001/plan.md) and existing
task dependencies. This priority view does not authorize new semantics or create
72 parallel tickets. The detailed handoff tables below remain the single owners
of individual findings; consolidate overlapping mechanisms before implementation.

| Priority / disposition | Existing owner and dependency | Next acceptance evidence / stop and approval boundary |
| --- | --- | --- |
| Immediate delivery prerequisite: clarify resource profiles and complete the useful source kernel | LOG-003, B1/B2/B5; current default-budget failure and unfinished UTF-8/JSON/log application | Name cumulative/live/physical units; just-enough/one-below per engine, full corpus with complete observations, physical costs separately. Keep defaults until approved; stop on disagreement/incomplete outcome. Then library-first owned decoding and replaceable grouping, not a new core primitive. |
| Immediate source-quality follow-through: close required execution gaps and strengthen useful tests | PROCESS-016/A1, LOG-002 and B1; [LR17 implementation checkpoint](../experiments/log-cli-001/alpha-checkpoint.json), retained LR12 failure and short-circuit oracle limitation | LR17 unit results now have source red/green and wrong-update control; full qualification stays open. Indexed inout still needs its own scoped runtime/place review before support. Incorrect result/eager execution controls remain required; no ignore or graph test counted as source support. |
| Before another current native claim: requalify evidence producers and affected consumers | PROCESS-017 with M3-001/003 and B10; five stale live-layout bindings | Diff/impact review, current independent exporter/SSA observations, transport faults and affected native O0/optimized/layout cells. Stop on drift/mismatch; never refresh hashes alone. Keep Decision 0044 architecture, no automatic native-production claim. |
| Before assurance promotion: integrate classified failures and concrete correspondence | B10/B6/B7; unchanged Decision 0037 scope, current model/tool/exporter | Eight actual proof failures plus bad import/parser/wrong theorem/stale input; concrete values/events, not Boolean labels. Additional theorem/checker dependency needs approval; T02/T04/T06 gaps remain. |
| Before public API/layout freeze: deliver only abstractions required by real reuse | B3/B4/B5/B7/B9, actual two-provider/two-package/callback or resource consumer | Baseline free functions/explicit state/owned codec versus scoped capture, generic/dictionary/dispatch/view alternatives; valid clients, invalid escape, changed provider and independent layout/bytes; charge full costs. Public syntax, lifetime, ABI or package policy must be approved. |
| At actual concurrency/graph/reactive need: activate the prepared comparisons | B5/B6/B10, admitted application/runtime contract and FORMAL-001 as applicable | Locked/owned/snapshot and explicit-state controls with pending histories, backpressure, cancel/commit, cleanup, cycles, failure order and repeated-session resource accounting. Freeze workload/tool/limits before execution; functional tests need not wait for hardware, but hardware/timing claims do. |
| At compiler/tooling bottleneck or usable CLI: improve verified-task outcomes | B8/P01/P02/P03/P06/P09, current analysis/review consumer or runnable S1/S3 | Keep worklist; compare query/view/context changes with realistic search/compiler control, hidden behavior/impact answers and full repair time/tokens. Preserve inconclusive participant results and 0/20 impact result; participant/authority expansions require consent and scope approval. |
| At build/package/migration/self-hosting consumers: retain explicit closure and interop first | B9/M4/M5/M7/MIG0, actual package/version/source corpora | Cold independent build, same-interface changed behavior, target/config/tool drift, revoked grants and partial publication; real adapters before common migration IR, stage correspondence before self-hosting claims. New registry/solver/generator/trust policy requires approval. |
| Before release or superiority claims: qualify the whole supported product | LOG-005, B7/B8/B9/B10 and RELEASE-001, runnable complete application and exact deployment closure | Supported OS/SDK execution and enforcement, end-to-end useful workload costs, clean setup, real users and independent review. No certification, industry adoption, broad AI advantage or all-target security inferred from this campaign. |

### Complete finding routes; no duplicate implementation queue

These ten detailed tables contain 72 disposition rows (counts are navigation,
not 72 features or independent discoveries). Each row supplies recommendation,
existing owner, prerequisite/latest-safe point, acceptance probe, approval boundary
and reopen trigger; a column may combine fields. The priority view above groups
them, it does not replace their constraints.

| Batch | Detailed finding home | Rows | Reuse and remaining consumer boundary |
| --- | --- | --- | --- |
| B1 | [Core execution](../experiments/process-018/core-execution-review.md#results-and-accepted-contract-disposition) | 6 | Retain accepted order/checked core; source gaps, result-oracle strengthening and backend qualification remain. |
| B2 | [Data/libraries](../experiments/process-018/representation-contract-screening.md#b2-review-disposition-and-prioritized-development-handoff) | 4 | Owned library decoder, replaceable grouping and explicit profiles; new numerics/search only for unmet consumers. |
| B3 | [Calls/iteration](../experiments/process-018/callable-screening.md#prioritized-development-handoff) | 4 | One consumption/capture contract; no separate CLU, Rust and Gleam iterator implementations. |
| B4 | [Abstraction/types](../experiments/process-018/abstraction-review.md#b4-disposition-and-prioritized-development-handoff) | 8 | One behavioral/provider boundary; richer dispatch/type relations require an actual port and proposal. |
| B5 | [Memory/concurrency](../experiments/process-018/memory-concurrency-review.md#dependency-ordered-development-disposition) | 8 | Reuse ownership and service boundaries; source task/storage families and weak-memory composition remain gated. |
| B6 | [Failure/effects](../experiments/process-018/failure-effects-review.md#b6-synthesis-and-prioritized-development-handoff) | 8 | Preserve closed effects/constants and explicit failure histories. Its required current-consumer query experiment was executed by B8, not indefinitely deferred. |
| B7 | [Host/FFI](../experiments/process-018/host-boundary-review.md#options-strongest-objections-and-actionable-disposition) | 9 | Owned codecs/library interop first; wire identity, permission, lifetime and target ABI remain distinct. |
| B8 | [Tooling/AI](../experiments/process-018/tooling-query-review.md#dependency-ordered-development-handoff) | 9 | Worklist baseline, checked view as a hypothesis; no new persistent query engine or productivity claim. |
| B9 | [Packages/identity](../experiments/process-018/package-identity-review.md#prioritized-development-handoff) | 8 | One action/subject/authority separation across caches/upgrades; solver, migration and bootstrap remain consumer-specific. |
| B10 | [Backends/assurance](../experiments/process-018/backend-assurance-review.md#alternatives-and-prioritized-development-handoff) | 8 | Reversible LLVM plus C control, tests plus bounded proofs; stale native inputs are a prerequisite failure. |

Cross-batch overlap is intentional: B2/B7 share codec cases, B3/B5/B6 share
consumption/cleanup histories, B4/B9 share public identity and behavior, B6/B8 share
one finite-query experiment, B8/B9 share stale-context/action controls, and B1/B10
share source-observation contracts. Link or extend those cases; do not implement
parallel facilities merely because multiple languages suggest them.

### Deferred and declined, with evidence rather than forgetting

Decline interface-only executable caching (B9 wrong answer), counting every
nonzero verifier exit as a killed semantic mutant (B10 setup failures), and
Boolean policy labels as complete operation evidence (B10 wrong-value control).
Decline full-snapshot-per-query certificates as the current default (B8 costs),
eager traversal under the frozen streaming-consumption contract (B3 histories),
and uniform resource-budget claims across unlike accounting units (B2 failure).
None is a universal rejection under every workload.

Defer new syntax, collectors, handlers, public reflection, broad package solving,
common migration IR, GPU/reactive runtime and wider proof scopes until the named
consumer/contract exists. Serious alternatives and counterexamples remain in the
72 rows. They are not approved features, executed ANVL facilities or abandoned
research. Historical constraints and hypotheses stay in the 50 language records;
we do not invent explanations for a language's popularity.

Before activating any future row: freeze concrete source/schema/workload and
expected positive/negative outcomes, exact tools/targets, candidate contracts and
cost axes, numerical time/memory/output/search/sample/retry limits. Those budgets
must be chosen for the consumer **before results**, not fabricated now without an
implementation. Execute only supported/approved cells. Stop on authority/setup
failure, resource ceiling, decisive counterexample or a scoped sufficient answer;
retain the outcome and unresolved cells. A source-backed experiment outline is
not yet a preregistration. Reopen criteria in each row prevent both blanket
deferral and an endless survey.

Document upkeep: change the owning evidence and disposition first, then affected
F/P/interaction rows and DESIGN; run schema/coverage/development/status and
documentation freshness gates. Retain failed and dated records, record why a
decision reopens, and do not promote support labels without current vertical
evidence. This campaign did not resolve the broader PROCESS-018 authority/
presentation findings or qualify all reopened aggregate receipts.

## Read the comparison correctly

These are mechanism comparisons, not scores or a claim of interchangeable behavior.
The [inventory source map](language-feature-inventory-2026.md) supplies primary
references and selected versions for every language below. Rolling/draft references
must be pinned before experiments. A blank capability is never implied by omission:
cells list representative mechanisms, not every extension or library. Runtime,
library and tool facilities are explicitly labeled where needed.

### Data, control and abstraction

| Language | Repetition / callable composition (F02, F07-F09) | Data and typing (F03-F06, F15-F17) | Object/API abstraction (F10-F14, F18) |
| --- | --- | --- | --- |
| Rust | Loops, iterator-based `for`, closures | Structs, enums, generics, matching | Traits, impls, modules; static and explicit dynamic dispatch |
| C# | Loops, delegates/lambdas, iterator methods | Classes, structs, records, generics, patterns | Classes/interfaces, inheritance, properties, extensions |
| Python | Loops, comprehensions, closures, generators | Dynamic objects/collections; optional type hints | Classes, duck protocols; static protocols via typing tools |
| JavaScript | Loops, closures, iterators/generators | Dynamic objects, arrays, maps/sets | Prototypes/classes and modules |
| TypeScript | JavaScript mechanisms | Structural types, unions, narrowing, mapped/conditional types | Typed JavaScript classes/interfaces; types do not add runtime enforcement |
| Java | Loops, lambdas, library stream operations | Classes, records, enums, generics, patterns | Classes/interfaces, inheritance, packages/modules |
| C | Loops, function pointers | Scalars, arrays, structs/unions | Functions, structs and translation-unit boundaries; explicit dispatch tables possible |
| C++ | Loops/ranges, lambdas, coroutines | Classes, templates, concepts; library containers/variants | Classes, inheritance, virtual dispatch, templates/modules |
| PHP | Loops, closures, generators | Arrays, objects, declared types, enums | Classes/interfaces, traits and namespaces |
| Swift | Loops, closures | Structs, enums, optionals, generics | Classes, protocols and extensions |
| Kotlin | Loops, lambdas, library sequence operations | Null-aware types, inference and smart casts | Classes/interfaces, properties and extensions |
| Ruby | Loops, blocks, enumeration | Dynamic values, arrays/hashes, matching | Classes, modules/mixins and refinements |
| Perl | Loops, subroutines, closures | Scalars, arrays/hashes, references and contexts | Packages and conventional object dispatch |
| OCaml | Loops, higher-order functions | Inference, variants, records, GADTs | Modules/functors and objects/classes |
| Zig | Loops, function pointers | Structs, tagged unions, slices, compile-time parameters | Namespaced declarations and compile-time composition |
| Scala | Loops/comprehensions, higher-order functions | ADTs, generics, union/intersection types | Classes/traits, contextual abstractions and extensions |
| Haskell 2010 | Recursion, higher-order functions, lazy lists/comprehensions | Inference, algebraic types and polymorphism | Typeclasses and modules; not class-inheritance OOP |
| Elixir | Recursion, anonymous functions, enumeration | Pattern matching, tuples/maps/structs | Modules, behaviours and protocols |
| Go | Loops/range, function values/closures | Structs, slices/maps and generics | Methods, interfaces, embedding and packages |
| Erlang | Recursion, functions and comprehensions | Patterns, tuples/lists/maps | Modules and behaviour conventions |
| ANVL now | At cc2e1dfe: scalar/direct calls and bounded source while execute; callables/general iteration remain incomplete. At a7f55af (feat/enums, unmerged): `loop`, unit/valued `break`, `continue` and early `return` also execute; function values, closures and `for`/iterator forms still do not | At cc2e1dfe: fixed Copy arrays and bounded non-generic records/text execute; wider variants/generics remain narrower or layered. At a7f55af: signed integers, chars, Copy tuples, Copy enums and `Option`/`Result` (including generic enum instantiations), `match` over tuple/variant/literal/char patterns and text byte/scalar queries also execute; generic functions/records, match guards, affine tuples/enums and float literals stay outside source execution | Records/functions/modules; traits and dynamic dispatch deferred; at a7f55af public record/enum interfaces are still rejected by source elaboration. See F10-F18 evidence and the inventory's [2026-10-12 status update](language-feature-inventory-2026.md#2026-10-12-status-update), not parity. |

### Resources, failure and metaprogramming

This second table makes the runtime boundary visible. It does not rank safety,
latency or performance. Those depend on implementation, APIs, unsafe/foreign
boundaries and workload, and require separate measurements.

| Language | Resource / failure mechanisms (F19-F24) | Concurrency route (F25-F27) | Compile-time / dynamic adaptation (F28-F29) |
| --- | --- | --- | --- |
| Rust | Ownership/borrowing, drop; Result/Option and panic | Async syntax plus executor libraries; thread/sync libraries | Declarative/procedural macros; bounded constant evaluation |
| C# | Managed runtime; `using`/disposal, exceptions | Async/await plus .NET task/thread services | Attributes/reflection; source generators are compiler tooling |
| Python | Runtime-managed memory; context managers, exceptions | Async syntax plus event-loop/thread/process libraries | Decorators and dynamic object protocols |
| JavaScript | Runtime-managed memory; exceptions | Promises/async plus host scheduling; workers are host facilities | Dynamic properties/prototypes; no general compile-time macro system in ECMAScript |
| TypeScript | JavaScript runtime behavior | JavaScript/host mechanisms | Erased type-level computation; not runtime reflection over all TS types |
| Java | Managed runtime; try-with-resources, exceptions | Runtime/library threads and concurrency APIs | Annotations/reflection; annotation processing is tooling |
| C | Explicit storage/pointers; conventional status returns | Atomics and library/platform threads | Preprocessor and constant expressions |
| C++ | RAII, explicit/owning resources; exceptions and library result types | Library threads/atomics; coroutine syntax needs supporting types/scheduling | Templates and constant evaluation. Static reflection (P2996) is no longer draft-only: WG21 completed C++26 technical work in March 2026 with reflection included ([trip report](https://herbsutter.com/2026/03/); ISO publication not confirmed here), and GCC 16.1 (2026-04-30) implements it behind `-std=c++26 -freflection` ([GCC 16 changes](https://gcc.gnu.org/gcc-16/changes.html)). Count it only with that standard/compiler/flag scope, not as deployed parity across toolchains (corrected 2026-10-12) |
| PHP | Runtime-managed values; exceptions | Fibers plus supporting scheduling libraries | Attributes and reflection |
| Swift | ARC; explicit optional/error handling | Async tasks and actors | Protocol extensions; additional macro toolchain needs version-specific evaluation |
| Kotlin | Target-runtime memory; exceptions and nullable types | Suspension plus coroutine libraries | Target-dependent reflection/tooling |
| Ruby | Runtime-managed memory; exceptions and block-based resource APIs | Runtime/library threads/fibers | Dynamic method definition and reflection |
| Perl | Runtime-managed references; exception conventions | Interpreter/module-specific concurrency | Dynamic symbol/object facilities |
| OCaml | GC runtime; exceptions and result values | Runtime domains and supporting libraries | Module abstraction; syntax tooling/extensions evaluated separately |
| Zig 0.15.2 | Explicit allocation conventions, defer/errdefer, error unions | Library/platform facilities; no async parity claim here. Later releases are not reviewed in this row: 0.16.0 (2026-04-13) routes I/O through a `std.Io` interface whose `io.async`/`io.concurrent` return futures ([0.16.0 notes](https://ziglang.org/download/0.16.0/release-notes.html)); 0.17.0 is current (2026-10-01, [downloads](https://ziglang.org/download/)), checked 2026-10-12 | `comptime` and type inspection |
| Scala | Usually managed target runtime; exceptions and library result abstractions | Library/runtime concurrency | Inline, macros and derivation; experimental features excluded |
| Haskell 2010 | Non-strict semantics, IO sequencing; implementation memory management | Not established by the 2010 report alone; evaluate GHC/libraries separately | Typeclasses/deriving; modern GHC extensions require another baseline |
| Elixir | BEAM processes; exceptions and tagged-result conventions | Message passing, links/monitors; OTP supervision libraries | Macros and protocol machinery |
| Erlang | BEAM process/runtime management; exceptions | Messaging, links/monitors; OTP supervision libraries | Preprocessor and runtime/module facilities |
| Go | GC runtime; defer, error values and panic/recover | Goroutines/channels/select plus runtime scheduling | No general language macro system; generation is tooling |
| ANVL now | Affine/access/effect/resource foundations; broader memory and cleanup APIs incomplete. At a7f55af `Option`/`Result` `?` propagation executes for Copy payloads; contract-bearing functions are still rejected by source elaboration | Source async/actors deferred; service cancellation is not language concurrency (unchanged at a7f55af) | Bounded constants; macros/reflection deferred. At a7f55af source `const` declarations and type aliases are still rejected by source elaboration |

Additional official references for details beyond the original survey samples:
[Swift book](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/),
[Elixir guide](https://elixir.hexdocs.pm/introduction.html),
[Erlang reference](https://www.erlang.org/doc/system/reference_manual.html).
Detailed standard-library/package, debugger, FFI and deployment comparisons
(F30-F33) remain workload-specific follow-ups; this is not an exhaustive
support certification.

### Focused comparison: additional design perspectives

The 29 additions below make 49 external comparator entries in this document,
plus ANVL. Ada/SPARK and Pharo/Smalltalk are grouped families. Unlike the broad
tables above, these entries compare the selected differentiating mechanisms only;
unlisted everyday features are not marked absent. Primary references and version
limits are in the inventory's focused source map.

| Comparator | Mechanism to compare with ANVL | Shared capability / candidate | Existing home and next discriminating trial |
| --- | --- | --- | --- |
| Ada/SPARK | Selective contract/flow verification versus checked access and runtime boundaries | F19/F24; P02/P04/P08 | [Screening](languages/ada-spark.md) reuses access/effect research; compare an alias-sensitive operation and invalid foreign callers. Track premises, valid-case rejection and annotation cost; no SPARK execution. |
| Dafny | Auditable assumptions, adequate specifications and stable verification effort versus tests/bounded checks | F02/F24/F34; P02/P04/P08 | [Screening](languages/dafny.md) routes weak-law, assumed-body, timeout and audit-exit controls through B6/B8/B10. Use existing mechanized/certified-lowering work, not a new verifier mandate. |
| Koka | Inferred/polymorphic effects, handler lifetime and reuse versus the current closed effect set | F07/F19/F21/F24/F25; P01/P03/P08 | [Scoped review](languages/koka.md), B3/B5/B6/B10: zero/one/repeated/escaped resumption, exact cleanup/authority histories and unique/shared/cyclic memory cells. Preserve historical theorem premises and current implementation unknowns; no effect/runtime expansion. |
| Pony | Reference capabilities, scheduler progress and native trust versus ANVL access foundations | F19/F21/F25/F26; P08 | Reuse [screening](languages/pony.md), memory/access research and RI-SESSION-PROTOCOLS. Compare copy/transfer/locks under one contract; test overload/control progress and foreign authority separately from aliases. |
| Roc | Platform requirements and identity versus host permission, compatibility and lifetime | F22/F24/F30/F33; P07 | Reuse [screening](languages/roc.md) and portable-contract evidence. Two adapters, denied grants, stale identity and a legitimate version replacement; count glue/deployment costs without inferring containment. |
| Julia | Multiple dispatch and specialization/fusion versus constrained operations and explicit kernels | F04/F06/F12/F13/F15/F32; P04 | [Scoped review](languages/julia.md), B2/B4/B8/B9/B10: two-axis extension/intersection and visibility contract, plus cached/fused pure work. Preserve observations before cold/warm/code-size/allocation/runtime comparisons. |
| Racket | Hygienic/phase-aware generation versus ordinary libraries and checked source generation | F18/F28/F29/F34; P07/P09 | [Screening](languages/racket.md), B3/B6/B7/B8/B9/B10: capture, duplicate work, phase mismatch, denied build I/O and untrusted diagnostic output; preserve source mapping before cost/repair scoring. |
| Idris 2 | Indexed/one-use/erased relationships versus bounded generics and affine/runtime checks | F15/F17/F19/F24; P08 | [Scoped review](languages/idris2.md), B4/B5/B8/B10: length/usage/erasure negatives and trusted-assumption controls before elaboration/repair claims. RI-LINEAR-RESOURCES and existing proof-scope gate remain; a total marker alone is not certification. |
| Pharo/Smalltalk | Live object inspection/change versus rebuild and identity-bound replay | F27/F32/F34; P03/P06 context, existing RI-LIVE-ENVIRONMENT owns the live-development trial | [Screening](languages/pharo-smalltalk.md), B8/B9/B10: retained closure/initialization, dependent edits, source/image drift and denied mutation; cold replay and external effects precede latency claims. |
| APL | Compositional arrays versus loops, named pipelines and inspectable shape expansions | F04/F06/F08/F09; P09 | [Scoped review](languages/apl.md), B2/B3/B8/B10: fixed shape/size/origin policy, empty/mismatch/overflow cases, then real tokens and total repair cost. Reuse density/array evidence without confusing different reshape contracts. |
| Hazel | Source-bound context and visible unfinished obligations versus realistic lexical/search context | F07/F32/F34; P01/P02/P09 | [Screening](languages/hazel.md), B1/B8/B10: same-name/stale contexts, absent helpers and insertion/deletion/reordering tasks. Keep build rejection and explicit ambiguity; hidden behavioral oracles and matched budgets, not typecheck-only productivity. |
| Unison | Content/name/domain identity versus ANVL accepted content/lineage and migration rules | F18/F31/F32/F34; P03/P05 | [Screening](languages/unison.md), B4/B8/B9/B10: valid renames, distinct same-shaped domains, coexisting versions, same-typed changed behavior and revoked authority; reuse obligation/semantic-graph research, no identity replacement. |
| Bend 2 (2026-09-29) | Implementation-linked assurance and resource-aware programming/tooling alternatives | F01/F04/F06/F07/F15/F18/F19/F22-F28/F30-F34; existing P01/P02/P04/P05/P09 | [Research and bounded trials](../experiments/process-018/bend-lean.md) route into B1-B10. The seven-statement audit and B10 follow-through are recorded; wider operational correspondence remains a prerequisite. Decision 0048 is accepted shift authority, but the proposed numeric proof trial cannot expand Decision 0037 or install tools without approval. No Bend execution. |
| Gleam (2026-09-29) | Small typed APIs with checked decoders, compositional calls, binary patterns and typed service boundaries | F05/F07-F10/F16/F18/F22-F28/F30-F34; P05/P09 | [Language record](languages/gleam.md) routes the documented mechanisms to B2-B9. Reuse handwritten decoders, ordinary calls, component adapters and bounded-message controls. Module precedent already exists in Decision 0016; the additional comparisons remain unrun. |
| CLU (2026-09-29) | Abstract operations and scoped traversal versus explicit state/pull cursors; failure/interface boundaries | F07/F08/F10/F18/F23/F24; P09 | [Record](languages/clu.md) and [shared screening](../experiments/process-018/callable-screening.md) add lockstep traversal, skipped callbacks and private-representation tests to B3/B4/B6. Historical review, not a CLU runtime or new exception policy. |
| Common Lisp (2026-09-29) | Explicit recovery policy and acquisition-aware cleanup | F23/F24/F32; P02 | [Record](languages/common-lisp.md), B5/B6/B8: compare Result/manual repair, library recovery choices and data-only checked proposals; test repeated external effects and cleanup failure. No runtime restart adoption. |
| Scheme (2026-09-29) | Tail-space guarantees, hygienic expansion and control re-entry | F07/F19/F23/F28/F32 | [Record](languages/scheme.md), B3/B5/B6/B8/B10: literal re-entry/resource traces and tail-space/debug observation contract; retain accepted source order. |
| Interlisp (2026-09-29) | Integrated assistance and explicit change history | F18/F32/F34; P02/P03 | [Record](languages/interlisp.md), RI-ASSISTIVE-ENVIRONMENT/B8/B9: ambiguous near-match, stale edit, dependent undo and cold replay. Suggestions cannot grant themselves authority. |
| Self (2026-09-29) | Uniform abstraction, optimized debugging and guarded dispatch | F12/F13/F27/F32/F34 | [Record](languages/self.md), B4/B8/B10: changed inlined provider, unseen receiver and cold replay; rebuild is baseline, not automatic JIT/live-patch implementation. |
| Oberon (2026-09-29) | Explicit module/low-level boundaries and implementation economy | F07/F10/F13/F18/F30/F31 | [Record](languages/oberon.md), B4/B7/B9/B10: two-provider port, private representation and initialization effects; compare compiler plus app/adapter costs. |
| Prolog (2026-09-29) | Demand-driven tabled queries with explicit completeness and update semantics | F23/F24/F32/F34; P01/P02/P03 | [Record](languages/prolog.md), B6/B8/B9/B10: same requested answers as bounded Rust analysis; growing terms, negative cycles, stale facts and exhausted budgets. No public logic syntax selected. |
| Datalog/Souffle (2026-09-29) | Finite recursive relations and checked explanations | F24/F32/F34; P01/P02/P03 | [Record](languages/datalog-souffle.md), same B6/B8 analysis comparison: alternate/last-proof deletion, explanation ties/truncation and rule/input identity. An engine can remain internal/library-level. |
| Lustre (2026-09-29) | Clocked state and trace-preserving compilation | F24-F27/F33/F34 | [Record](languages/lustre.md), B5/B7/B10: initialized counter, sampled edge/reset traces, target deadline and exact theorem entry point. Simulation does not replace physical timing evidence. |
| Futhark (2026-09-29) | Array value/cost contracts and consuming parallel operations | F04/F06/F07/F19/F24-F26/F33 | [Record](languages/futhark.md), B2/B3/B5/B6/B7/B10: compare scalar/snapshot, consuming/disjoint and checked access-plan candidates. Include ragged work, overlap, numeric grouping and completion before release. |
| Chapel (2026-09-29) | Separate operation, scheduling and placement | F04/F08/F19/F21/F25/F26/F33 | [Record](languages/chapel.md), B2/B3/B5/B7/B8/B10: same logical workload across local/task/placement candidates; count communication and nested work, not just kernels. No PGAS runtime selected. |
| Fortran (2026-09-29) | Array snapshot contracts, locality and descriptor-aware interop | F04/F06/F19/F22/F25/F26/F33 | [Record](languages/fortran.md), B2/B5/B6/B7/B10: independent stride/layout and failure-order checks; copied adapter versus checked view/generated adapter. Compiler documentation inconsistencies require pinned trials. |
| COBOL (2026-09-29) | Policy-bound numeric and record migration | F03/F05/F06/F18/F22/F23/F31; P05/P07 | [Record](languages/cobol.md), B2/B6/B7/B9: scaled-integer/library/generated adapter with equal rounding, range, bytes and failure contracts; distinguish logical values from wire compatibility. |
| Forth (2026-09-29) | Explicit composition, staging and environment assumptions | F07/F19/F20/F22/F23/F28/F32/F33; P09 | [Record](languages/forth.md), B3/B5/B6/B7/B8/B10: named-value calls versus library composition/checked view; type/lifetime/effect mismatch, write-then-fail and denied build authority before token/footprint claims. |
| Eiffel (2026-09-29) | Behavioral interfaces and checked provider substitution | F10/F12-F14/F16/F23/F24/F32; P03/P08/P09 | [Record](languages/eiffel.md), B4/B6/B8/B9/B10: composition/interface/view alternatives with changed admission/helper meaning, narrowed type, stale contract and monitoring settings. No inheritance selection. |

Read these as alternative mechanisms inside shared batches, not 29 new feature
implementations. Initial review priority is SPARK/Dafny/Koka/Pony/Hazel/Unison
because they directly touch the existing assurance, effects, access and semantic
tooling foundations. The remaining entries join their workload-specific batches.
Priority does not approve rework or supersede accepted milestones.

Bend 2 adds a 2026-09-29 focused follow-through, not a new priority queue.
Its dossier owns the source/trust-boundary review, first implementation-linked
Lean comparison and additional feature trials. Existing F/P IDs and B batches
own adoption; no compiler dependency or language redesign follows from inclusion.

Existing coverage found during this update includes SPARK anti-aliasing/ownership,
Hazel typed holes and diagnostics, Unison identity/refactoring, and
RI-LIVE-ENVIRONMENT's Smalltalk lineage. Other rows link a relevant research home,
not a claim that that home already completed a study of the new comparator.

### Rattle research preview, 2026-12-18

**F24, F32 and F34 · B8 and B10.** Reuse the [zlib experiment](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/zlib/README.md)
design. Check several implementations against one small independent
specification. For ANVL, replay a codec through both interpreters and
native code, then corrupt one output byte to check the oracle. Compare
fresh and edited builds after changing a helper body and then its contract.
Record which obligations each edit invalidates.

The [sub-100 ms incremental build goal](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md)
is not a measurement. [Interactive rechecking](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/REFERENCE.md)
gives no verdict and `--unproved --incremental` skips proofs. The
[opt-in benchmark](../examples/basics/bench/README.md#experimental-rattle-comparator)
requests proofs and checks answers separately. No Rattle results yet.

The [Rust dialect](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md)
checks overflow but trusts desugaring. The [backend theorem](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/refinement/README.md)
relates Rattle MIR to a model of x86-64 Linux, excludes foreign code and
allows resource failure. The [trusted base](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
includes the frontend, AnTT, driver and proof and build caches. Neither
AnTT nor that backend establishes correspondence with ANVL semantics.
[Decision 0037](../spec/decisions/0037-bounded-mechanized-assurance-bridge.md)
covers seven test-only Lean model obligations and remains unchanged.

Use [AnTT first for optional proof exploration](AnvlProofs.antt) and Lean 4
as the backup for independent comparison on shared claims. Leave any
disagreement open. Both the model and the [Lean crosscheck](../experiments/mechanized-assurance-001/lean/Crosscheck.lean)
address two missed faults. An in-bounds host match advances exactly once.
Exhausting fuel during the body yields an incomplete result.
The LOG model covers group updates after filtering, decoding and key lookup.
The CSV model covers first-field tokens before storage limits, including
quoted fields split across chunks. Neither proves the whole application.

From the repository root, use `antt` and `antt-core` from the
[pinned upstream revision](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/README.md) on `PATH`.
Set `ANTT_LIB` to the absolute path of its `antt/lib` directory.

```sh
(
  set -eu
  test -f "$ANTT_LIB/antt-project.json"
  trial=$(mktemp -d)
  mkdir "$trial/src"
  cp research/AnvlProofs.antt "$trial/src/Lib.antt"
  cd "$trial"
  python3 - "$ANTT_LIB" > antt-project.json <<'PY'
import json, sys
json.dump({"name": "anvl", "mounts": {"std": sys.argv[1]}}, sys.stdout)
PY
  export ANTT_CACHE_DIR="$PWD/cache"
  antt check src && antt-core --kernel both "$ANTT_CACHE_DIR"
)
```

This adds no gate, embedded checker or dependency. Upstream
[pins nightly-2026-08-15](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/rust-toolchain.toml)
and requires `overflow-checks = true` when embedding to prevent unsound
proofs from wrapping arithmetic.

### Rattle benchmarks, 2026-12-21

[Wes Eklund’s thread](https://x.com/WesEklund/status/2135060692575072467)
reports external results for Rattle `3237c149`. In [experiment E](https://github.com/weklund/rattle-bench/blob/43e22aeb2533af7758688699d4ac0ccda7352999/results/phase3a/report.md),
cold debug builds took 488 ms with `--unproved` versus 106 ms with Cargo
at 111 lines, and 565 versus 4,086 ms at 99,987 lines. At that size a
warm session edit took 49 ms versus 1,353 ms for incremental compilation
in a fresh Cargo process. D2 compared different commands (about 1.5 s for
a `.dev` recheck without linking versus 2 ms unproved). This cannot isolate
proof cost. Time recheck, proof verdict, linked binary and correct result
separately.

On the same four Rust files, [logpulse](https://github.com/weklund/rattle-bench/blob/43e22aeb2533af7758688699d4ac0ccda7352999/results/phase5/raw/experiment_l.json)
medians were 29.85 ms in the unproved dialect and 43.27 ms in Rust.
A [separate native proof attempt](https://github.com/weklund/rattle-bench/blob/43e22aeb2533af7758688699d4ac0ccda7352999/results/phase5/raw/l3-proof.json)
left ten functions open after automation. The [eight failed proof-enabled builds](https://github.com/weklund/rattle-bench/blob/43e22aeb2533af7758688699d4ac0ccda7352999/results/phase6/raw/n2_probes.csv)
included unsupported input. Check planted faults independently of the trusted
frontend and confirm the reason for each rejection.

[Native i32 matrix multiplication](https://github.com/weklund/rattle-bench/blob/43e22aeb2533af7758688699d4ac0ccda7352999/results/phase4/report.md)
took about 1.28 ms both proved and unproved, versus 14.06 ms with checked
dialect slices. Inspect generated code, require bounds and overflow proofs
before removing checks, and retain failure cases. Count allocations before
attributing [small vector churn](https://github.com/weklund/rattle-bench/blob/43e22aeb2533af7758688699d4ac0ccda7352999/results/phase3b/report.md) to the allocator.

### Finite-state application logic

[@DavidKPiano](https://x.com/DavidKPiano/status/2135016077558210695)
and [his exchange with Michael Arnaldi](https://x.com/DavidKPiano/status/2135027089619169704)
suggest separating finite control states from
[data](https://stately.ai/docs/context), retaining values that change which
transitions are legal. In [CSV](../examples/csv-to-jsonl/fields.anvl),
the same phase handles names and numbers. The field determines what a
comma means, and 256 versus 257 name bytes changes the result.

Start with [Developer Alpha](../examples/basics/PERFORMANCE-GOALS.md#developer-alpha-priorities).
The [Linux terminal decision](../experiments/log-cli-001/live-cli/linux_supervisor.py#L55)
uses the sample taken after observing client exit or on a forced deadline.
Capture evidence before cleanup. Cleanup cannot erase failure.
[Completion](../experiments/log-cli-001/live-cli/anvl_log.py#L22)
distinguishes validated worker outcomes 0/2/3/4/5 from incomplete supervision
(125). Keep effects outside the decision. Verify real clocks, cgroups,
receipt identity and bytes, and whole-group cleanup on the OS.

Follow the [bank trace walker](../examples/testing/README.md#explore-traces-with-bounded-model-based-testing).
Check [generated traces](https://stately.ai/docs/graph) against independent
invariants and report the first difference on a shortest failing trace.
[Finite model checking](https://lamport.azurewebsites.net/tla/tools.html)
complements theorem proving. This bounded trial needs no new syntax,
external checker or runtime.

Proposed on 2026-12-25, after [two prompts](https://x.com/rodydavis/status/2136215262227468634)
that people give coding agents. One asks for the implicit state machines in an
app, the other for the dependencies that custom code could replace. ANVL could
answer both from the checked program. Neither is approved work.

- **Loose flags.** Booleans and optional fields that always change together are a
  state machine that nobody wrote down. Report a record whose fields allow
  combinations that no code creates, and suggest an enum that keeps each state's
  data in its own case. `match` then finds every place that forgets a state, and
  the [bounded trace search](../examples/testing/README.md#explore-traces-with-bounded-model-based-testing)
  could read its events from an enum. First mark the hidden states in three
  existing programs by hand. Count what a simple rule finds, misses and reports
  wrongly before adding a warning.
- **Barely used packages.** Once ANVL has packages, show how much of each one a
  program reaches, including those it brings along. Offer to copy a small part
  with its source, version and licence noted. A copy no longer receives security
  fixes, so list copies where an audit will see them, and keep code that handles
  untrusted input or cryptography as a package.

On 2026-12-21 we rejected the lightweight stop hook after 10/12 correct
CSV exits versus 12/12 with the unchanged baseline, despite matching bytes.

The integrated terminal decision (C) rejects stale evidence. Replay
[33 simulated histories](../experiments/log-cli-001/live-cli/launcher_tests.py#L146)
without a worker from `live-cli` with
`python -B -c "import launcher_tests as t; print(t.completion_contract())"`.
On Linux, C passed 9/12 OS controls and 78/88 CSV cases. Eight CSV
failures had stop-post timeouts and two stopped without output.
Waiting for client exit between queries (scratch D) cut property calls
from 146 to 41 across seven matched launches but passed only 5/7 versus
C’s 7/7. Reject D. Next, timestamp hook entry and receipt creation to test
whether startup consumes the 250 ms window.

### Developer Alpha research leads, 2026-12-21

Keep [Linux completion and startup](../examples/basics/PERFORMANCE-GOALS.md#developer-alpha-priorities)
first. These are proposed comparisons. All external timings below come from
the projects. We have not reproduced them.

**Explain an expensive copy.** [Yariv Sadan](https://x.com/yarivs/status/2135068541208654223)
documents [Alien’s optimizer diagnostics and scalar references](https://github.com/alienlang/alien/blob/ff36c3cd1ede2d3aa464a5120c6e2cf56bbd6403/bench/rattle/README.md#clean-room-ideas-inspired-by-rattle).
For a measured hot copy, try reporting where the [private array analysis](../crates/anvl-native/src/shared/native/codegen/arrays.rs)
retained a snapshot and why. Compare a single buffer with a branch that
swaps two buffers. Check the old values and charges independently. Measure
time to locate the copy and build cost.
Compare executable bytes with diagnostics on and off. A hot profile cannot
establish safe aliasing.

**Match the work and the proof.** [Edgars Nemše](https://x.com/EdgarsNemse/status/2134778331371311168)
points to [Rattle JSON](https://pnp.fun/rattle-json/). The [nine-file means](https://github.com/MuncleUscles/rattle-json-ratchets/blob/7ebb8a127241859f9d4b6c94c335152d6d65c868/README.md#L40-L49)
put Rattle JSON ahead of simdjson for DOM construction (3.68 vs 2.89 GB/s)
and behind with eager traversal and float conversion (2.04 vs 2.37 GB/s).
Keep both separate from validation, typed decoding and modeled cycles.
The [parser contract](https://github.com/MuncleUscles/rattle-json-ratchets/blob/7ebb8a127241859f9d4b6c94c335152d6d65c868/candidate/dom_parser.rattle#L780-L781)
covers tape and string output. The [library build](https://github.com/MuncleUscles/rattle-json-ratchets/blob/7ebb8a127241859f9d4b6c94c335152d6d65c868/scripts/build_ffi_lib.sh#L145-L184)
uses `link --unproved` and the [Rust wrapper](https://github.com/MuncleUscles/rattle-json-ratchets/blob/7ebb8a127241859f9d4b6c94c335152d6d65c868/crates/rattle-json-rs/src/lib.rs#L317-L345)
also converts numbers. Keep parser proofs, wrapper tests and evidence
for the shipped binary separate. In [LOG](../examples/log-analysis/kernel.anvl),
split `\uD83D\uDE00\u0000` at each input boundary in a valid service name.
Expect decoded bytes
`f0 9f 98 80 00`. Remove the low surrogate and require a Unicode error.

**Challenge the claim.** [Hillel Wayne](https://buttondown.com/hillelwayne/archive/formal-methods-theater/)
asks what a proof buys us. For ANVL, describe the failure it rules out,
who can check the intended rule, which assumptions it needs and what
connects the model to the running program. Pick the simplest check that
exposes the fault. For a proof claim, rerun the checker on the named target.

On 2026-12-21 AnTT accepted all 50 declarations in the original model.
In a temporary copy we replaced every `push` equation with `push s b = s`.
The prefix through [chunk_invariant](AnvlProofs.antt#L273-L280) still
passed. Ignoring every token is consistent across chunk boundaries.
The full copy failed in [decode_tail](AnvlProofs.antt#L289-L300), which
[quoted_round_trip](AnvlProofs.antt#L297-L300) needs. A separate check for
`"",` reached `number []` in the original and stayed in `startName` in the
faulty copy. This checks the transition before name-length validation.
Neither theorem covers the [actual byte store](../examples/csv-to-jsonl/fields.anvl#L73).
Keep the [quoted comma and 256/257-byte controls](../experiments/log-cli-001/csv_fixtures.py)
on the executable. Likewise, rejecting missing shutdown evidence is a
safety property. Whether the evidence arrives within 250 ms needs an OS test.

**Find affected work.** [Mark Kretschmann](https://x.com/mark_k/status/2134987138684899572)
describes [SpannerCG](https://github.com/cloudspannerecosystem/spannercg/blob/b4f30132ff1c80596efc96154861bfd3c344b17d/README.md#language-support).
Start locally with [ANVL direct callers](../DESIGN.md#caller-impact) and
[Cargo test selection](../tools/affected.py). Compare time, files read and
missed dependents against ordinary search. Include an indirect call and a
stale index. Broaden checks when dependencies are unknown.
[Tomas Vykruta](https://x.com/tvykruta/status/2135051134892912721)
highlights conflicts between individually green edits. Keep checking the
[combined candidate](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue). Count repeated tests, waiting and missed failures.
[François Chollet](https://x.com/fchollet/status/2135076988218146893)
warns how hard it is to remove complexity. For each added tool, measure
both the work it removes and its upkeep.

**Later comparisons outside the fixed scores.**

- [Adam Hearn](https://x.com/adamhearn/status/2134904329954025794) and
  [Blood](https://blood-lang.org/) suggest testing per-function reuse in the
  [paired edit](../examples/basics/bench/README.md#paired-edit-benchmark).
  Change a callee’s effects and compare the caller diagnostics with a fresh
  build. Time through a correct result as well as rechecking.
- [Ludo](https://x.com/ludo_txtx/status/2135020491270156786) asks whether
  tooling can carry a new language idea. Try a check on existing compiler
  data first. For future accelerators, borrow [Vx placement and transfer rules](https://vxlang.org/docs/heterogeneous.html).
  Reject an unreachable transfer and include copies and synchronization in
  any comparison with the scalar CPU path.
- [Marcelo Design X](https://x.com/MarceloDesignX/status/2134832695360286869)
  suggests a CPU rendering workload. [Prisma’s comparison](https://github.com/Mdx2025/prisma-render/blob/f7a91712204d5c6326826a230018a159b6e488cd/README.md#cpu-benchmarks)
  changes winner with resolution. Fix scene, camera, thread count and an
  image error target. Report scene preparation and rendering separately.

### Faster builds and proved optimizations, 2026-12-25

Four posts raised what ANVL should copy. These are proposals, not approved work,
and all speedups below are the authors' own. To judge them we timed ANVL
`01f339c` on one Windows computer with a generated program of 1,000 functions and
7,000 lines, taking medians of three runs:

| Step | Development build | With `--llvm` |
|---|---:|---:|
| Check and lower the source | 300 ms | 293 ms |
| Generate machine code | 54 ms | 3,617 ms |
| Check the toolchain files | 97 ms | 81 ms |
| Link | 71 ms | 64 ms |
| Start and run the program | 165 ms | 154 ms |

- **Reuse optimized code: worth a small trial.** [One team](https://x.com/corentinanjuna/status/2135855926619816388)
  reports optimized rebuilds of a very large program 41 to 72 times faster by
  managing LLVM's work itself. ANVL hands every build to a single Clang process.
  Split the module, compile the parts side by side and reuse those whose IR did
  not change. Keep it if a one-function edit takes under 1 s at this size and the
  program runs as fast as before.
- **A backend of our own: no.** [Pulse](https://x.com/LukeParkerDev/status/2136389857496948837)
  replaces LLVM for Blood and reports development builds 25 times faster. ANVL
  already avoids LLVM there, and Cranelift takes 54 ms. Shorten the front end and
  the fixed costs first.
- **Generate C for a compiler like FTLC: one trial after self-hosting.**
  [FTLC](https://x.com/Rysana/status/2136552385015349402) writes a C or C++ program
  straight to an executable, without object files, an assembler or a linker. Its
  first public release is from December 25, 2026. The [405 times](https://rysana.com/ftlc)
  on its page compares all cores with GCC on one thread. Only x86-64 Linux is
  [marked stable](https://github.com/rysana-os/ftlc/blob/master/docs/targets.md). It
  [links only what it compiled](https://github.com/rysana-os/ftlc/blob/master/docs/differences.md),
  so it cannot take the object files ANVL makes now. Generated C would also give a
  self-hosted compiler more independent ways to be built. Try one benchmark: the
  same C through FTLC, GCC and Clang, against the LLVM build above, where Clang takes
  3.6 of about 4.2 seconds.
- **Let a proof remove a check: after self-hosting.** In [lean-native](https://github.com/lfglabs-dev/lean-native)
  an untrusted search proposes a faster form, and a small checker accepts it or
  keeps the plain one. Its best result, 1.44 ms against 1.51 ms for tuned C, is a
  prototype. Its main branch takes 105.3 ms on that program. Clang vectorizes a
  plain sum over an array but not the same sum with overflow checks, which ANVL
  always has. Start with a range proof for one counted loop.
- **Derive a compiler step from the rules: one small trial.** [Meijer's thesis](https://repository.ubn.ru.nl/handle/2066/114054)
  of 1992 calculates compilers from the meaning of a language. Most memory faults
  found this month were in how lowering decides when to drop an owned value.
  Extend the [small Lean model](../spec/decisions/0037-bounded-mechanized-assurance-bridge.md)
  to say that every path drops each value exactly once. Then check the rules for
  branches, matches and loops against it.

### Evidence for seven open language choices, 2026-12-25

[Decision 0056](../spec/decisions/0056-refuse-four-silent-mistakes.md) settled the
first five. The last two were [tried on a branch](#two-trials-2026-12-25).
[Decision 0057](../spec/decisions/0057-give-an-inout-value-back.md) then adopted the
sixth. Text positions still count characters, and an index makes them cheap to
reach. The Rust results come from compiling each pattern with `rustc`
1.100.1. The last column counts the 693 `.anvl` files in this repository.

| Choice | Evidence | What it touches here |
|---|---|---|
| Refuse an ignored `Result` | In [a study of distributed systems](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/yuan), 92% of the catastrophic failures came from mishandling errors the software had already reported. Rust warns. | One file, by a text search |
| Refuse changing a value while `==` compares it | Rust refuses it for owned values (E0505, E0506). For plain numbers in C the result is [undefined](https://wiki.sei.cmu.edu/confluence/display/c/EXP30-C.+Do+not+depend+on+the+order+of+evaluation+for+side+effects). | Nothing, because it cannot be built today |
| Refuse reading an owned value through a branch | Rust allows it and moves the value, so a later use is an error (E0382). | Nothing, and it can be allowed later |
| Refuse a float literal that becomes infinity | Rust and [Java](https://docs.oracle.com/javase/specs/jls/se21/html/jls-3.html) refuse it. | No file |
| Allow an enum case `A()` | [Swift removed it](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0155-normalize-enum-case-representation.md) because its type confused people. Rust allows it. | The grammar only. The compiler and [Decision 0047](../spec/decisions/0047-complete-nominal-identity-and-admission.md) already allow it |
| Let a function empty an `inout` value and refill it | [Swift has this rule](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0390-noncopyable-structs-and-enums.md). Rust refuses it (E0507), and people use `mem::take`. | 155 statements like `x = f(take x)` in 18 files could change |
| Count text positions in bytes | [Rust](https://doc.rust-lang.org/std/primitive.str.html) and [Go](https://go.dev/blog/strings) do. PyPy counts characters and keeps [an index](https://sources.debian.org/src/pypy/7.3.3%2Bdfsg-2/rpython/rlib/rutf8.py) with one entry per 64 characters. | 17 files read text by position |

### Two trials, 2026-12-25

Both were built on the branch `codex/trial-inout-text-index`. The owner adopted them
the same day ([Decision 0057](../spec/decisions/0057-give-an-inout-value-back.md)).
Timings are medians on one Windows computer.

**An index for texts that are read out of order.** The goal was that jumping costs
about as much as reading in order. The first far read notes the byte offset of
every 64th character up to there, and later reads start from the nearest one.

| 32,768 characters, one to four bytes each | Before | With the index |
|---|---:|---:|
| Interpreter, 150,000 reads in order | 0.27–0.30 s | 0.26–0.29 s |
| Interpreter, 150,000 jumps | 0.80–2.31 s | 0.27–0.32 s |
| Native, one jump | 13–65 µs | 11–22 ns |

It changes no rule and no answer. Parsing the ANVL parser's own source takes the
same time and memory. The browser build does not need it, because it already
stores one word per character. The native runtime keeps marks for the four texts
used last, so jumping between five long texts in turn still walks each time.

**Taking an `inout` value and filling it again.** The goal was simpler programs that
run as fast and stay safe. `take p` may empty an `inout` parameter if every way out
of the function finds it full again. We converted the ANVL parser, scanner and
resolver and the three collections they use:

- All 122 `x = f(take x)` statements left the parser. The parser and the resolver
  together went from 340 uses of `take` to 49 and lost 48 of 944 lines of code. The
  collections and the scanner grew by 14, because the trial kept the old functions
  behind new ones. The adopted library calls itself with `inout` directly. It is
  shorter than before, and the interpreter runs it about 8% faster.
- A lookup no longer returns the map beside its answer, so
  `match map_get(take names, key, ...) { (rest, found) => { names = take rest; ... } }`
  becomes `map_get(inout names, key, ...)`.
- Both versions print the same tree for 219 files and the same result for 200 random
  import graphs. Native speed is the same. In the reference interpreter the parser
  takes about 10% longer.
- Over 7,000 random programs with loops, early returns and panics match a model in
  the interpreters, most of them in native code too, with no memory error.

Its limits: `?` cannot be used while a value is out, and a function that takes a
value and then fails must still put something back. If a call panics in between,
the caller's variable stays empty, which is safe because a panic cannot be caught.

### Which faults could the checks see? 2026-12-21

This audit changed temporary copies of the [AnTT model](AnvlProofs.antt)
and [Lean model](../experiments/mechanized-assurance-001/lean/Anvl/MechanizedAssurance.lean).
On Ubuntu the original AnTT model passed both kernels with fresh caches.
Lean 4.33.1 reported seven axiom-free theorems and reproduced the frozen
[72 abstract rows and seven selected results](../experiments/mechanized-assurance-001/lean/Crosscheck.lean).
These trials measure sensitivity to chosen faults. They establish neither
a compiler bug rate nor a ranking of proof assistants.

| Same 20 one-change faults | AnTT proofs rejected | Lean proofs rejected | Additional detections from Lean execution |
|---|---:|---:|---:|
| [Eight frozen controls](../experiments/mechanized-assurance-001/test_mechanization.py#L18-L27) | 8 | 8 | — |
| Return bypasses postconditions, cursor skips one or accepts end of input, fuel misclassified in either phase | 5 | 0 | 5 |
| Fitting capacity rejected, allocation skipped, or only the outcome tag wrong | 0 | 0 | 2 |
| Panic enters postconditions, resource abort returns, failed postcondition returns, passed postcondition stalls | 0 | 0 | 0 |

Both missed the four transitions and the tag-only error. Adding those four
transition equations and the full successful capacity result in scratch
caught all seven targeted faults in each model. Retain one clean control.
An equivalent change from `i < n` to `i + 1 < n + 1` on naturals also broke
the AnTT host proof. A broken proof can mean the argument needs updating.

In an overlapping AnTT trial, ten of 30 faulty variants passed. Besides the seven above, changing the LOG used count to capacity
for existing or filtered records survived because the two success properties
assume a full table. Dropping a byte from an unquoted CSV name survived too.
Generalizing both counts and checking one bare-field step, together with
the five shared properties, rejected all ten. All additions stayed in scratch.

**Keep, repair or combine**

- Keep real panic, fuel, bounds and snapshot checks. [T01](AnvlProofs.antt#L43-L55)
  gives uniqueness for a function even when its answer is wrong. T04
  assumes distinct input and restates it. Reversal constrains order, but
  cannot establish what ran during cleanup. T05 accepts an expected key
  separately. Lean matched request B against supplied B with only A in the
  transcript. The [runtime](../crates/anvl-runtime/src/lib.rs#L4181-L4196)
  compares the indexed request. Check that relationship directly.
- Repair [the mutation verdict](../experiments/mechanized-assurance-001/test_mechanization.py#L107-L117)
  first. Eight simulated tool failures passed this test. Require a healthy
  baseline and the intended theorem error. The real eight failed as intended.
  One fresh run of [Crosscheck](../experiments/mechanized-assurance-001/check-mechanization.ps1#L78-L89)
  can feed three consumers under identical inputs. Keep the exit code, exact
  rows and digest. Three failing variants still printed the full correct output.
- The [Python probe](../experiments/mechanized-assurance-001/probe.py#L90-L107)
  caught its eight controls yet accepted a normal return relabeled as an
  abort on all 16 sampled return cases with live values. Compare the actual
  outcome to the intended outcome. A [scoreboard](../examples/basics/run.py#L328-L350)
  simulation passed with zero settled cases. Require a nonempty settled set.
- The [Linux completion checks](../experiments/log-cli-001/live-cli/launcher_tests.py#L342)
  rejected nine of twelve in-memory changes. Add focused checks for a Boolean
  client status, a remaining control group and disagreement between hook and
  unit before taking the short cleanup path. Keep OS timing tests separate.

**Two external comparisons**

[Ivan Novikov](https://x.com/d0znpp/status/2135070811765838079) raises the
question of what is trusted. The [AnTT tally](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/docs/overview.md#L75-L81)
groups checker, elaboration and cache issues. It does not establish eight
open kernel defects. The post's overall counts remain unverified here.
Use independent executable controls even when two models agree.

[Vincent Koc’s post](https://x.com/vincent_koc/status/2134872741446889622)
links a [maze comparison](https://github.com/vincentkoc/maze-eval/blob/11980da696ae9d6e3d2d8b301c578eda8881068b/README.md).
Only one board was timed, the winners used different algorithms and both
Rattle runs disabled proofs. For a future graph comparison, check complete
routes and unreachable exits on held-out boards. Time the same checked FIFO
search first, then compare algorithm changes separately.

### From laws to application checks

For B8 and B10, combine [Bend's separation of laws and proofs](../experiments/process-018/bend-lean.md#other-bend-2-ideas-shared-routing-not-feature-duplication)
with [Rattle's shared specification](#rattle-research-preview-2026-12-18).
Start with the [human-owned contract](../experiments/process-018/ai-native-contract.md#a-contract-that-survives-replacement).
Developer alpha comes first. These optional trials add no gate.

- **CSV.** Compare [actual name storage](../examples/csv-to-jsonl/fields.anvl)
  with the [token model](AnvlProofs.antt), accounting for its reversed
  accumulator. For the [quoted comma fixture](../experiments/log-cli-001/csv_fixtures.py),
  expect `a,b` as the exact byte sequence `61 2c 62` in hex. Change
  one stored byte without changing the length and require the byte check
  to fail. A space after the closing quote should produce a structure
  error on line 2 and no row.
  A proposed next step is to generate an AnTT obligation for the store
  from actual compiler output and review the translation independently.
- **LOG.** Replay the [capacity cases](../experiments/log-cli-001/live-cli/worker_tests.py)
  against [group updates](../examples/log-analysis/application.anvl).
  With 4,096 groups, a second sample of 9 ms for `g1000` contributes once,
  giving count 2, sum 10 ms and maximum 9 ms. A new group on line 4,097
  must yield `group_limit` with no report.

Track which assumptions connect the contract, function body, lowered code
and optimized output. Change each separately. Recheck affected claims,
including callers after a contract change and executable behavior after
optimization. Validate reuse against a fresh check and retain existing
checks until removing one is demonstrably safe. Compare with today's tests
on the same faults, recording edit cost, faults only one method catches
and effort to repair the code and proofs.

**Optional design comparison for F24/B6.** Start with today's affine
ownership and access rules (`take`, `read`, `inout`), enums, exhaustive
matches, `Option`, `Result`, `?` and checked indexing. Compare ways to
write the same change using inference, immutability by default, expressions,
explicit effects, composition and compile-time evaluation. Does reducing
helper and macro boilerplate make human review, diagnosis and repair
easier? Measure edit latency too. Prefer the simplest clear version.

Where a repeated gap remains, try a bounded refinement tying an index to
the live length of a particular collection. Compare [F* refinements](https://fstar-lang.org/tutorial/book/part1/part1_getting_off_the_ground.html)
and [Rattle ghost fields](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/REFERENCE.md#invariants-and-models).
In the proposed trial, prove invariants at construction and on every
update. Proof-only fields must never drive runtime decisions. Verify their
erasure in the emitted code and data layout. This leaves general dependent
types open and keeps the existing proof scope and alpha checks unchanged.

- In LOG, compare the compact empty marker `4096` with an enum for an
  empty cell or an occupied cell carrying a bounded index. Check
  `used <= 4096` and `slot < used` for each occupied cell. With `used = 2`,
  slot 1 is live, slot 2 is stale despite fitting the array, and 5000
  exceeds capacity. Preserve the table footprint and error behavior.
- In CSV, keep the `length < 256` guard on `name[length]`. The decoded
  byte count saturates at 257 so the parser can flag an overlong name
  while still checking structure. Only consider removing a second bounds
  check if the compiler emits one and proves it cannot fail.

Independently check any supplied proof. At the access itself the facts
must still apply to the same buffer and index, including after mutations
through aliases. When uncertain, retain the check and panic order. Follow
the specification for known failures and diagnostics. Keep [Decision 0054](../spec/decisions/0054-shared-native-lowering.md)
in force with no unsafe opt-out. Compare the compiled candidate against
the checked baseline on identical inputs, measuring code size, layout,
runtime and build cost.

### Zerolang byte search

Use the [pinned `core/find_byte@0.0.0`](https://github.com/vercel-labs/zerolang/tree/523dc7471ff62e69ec4bed3e393d6028bac86627/catalog/core/find_byte@0.0.0/)
as a small [offline comparison](../examples/basics/bench/README.md#optional-zerolang-byte-search).
Check `offset <= used` before `length <= used - offset`. The scan takes at
most `length` iterations and returns `r <= length`. Callers may index at
`offset + r` only if `r < length`. Always returning `length` satisfies these
bounds but misses every hit. Require the first relative match, or `length`
on a miss (zero for an empty window). For hex `ff 00 ff ff`, offset 1 and
length 3, searching for `ff` gives 1. Changing only the offset to 0 or only
the needle to `00` gives 0.

At this revision [`zero catalog verify`](https://github.com/vercel-labs/zerolang/blob/523dc7471ff62e69ec4bed3e393d6028bac86627/src/catalog/execute.ts#L327-L336)
lacks a `core/find_byte` adapter and leaves guest `rdx` at zero. A skip
can report `ok=true` with `executed=false`. The separate [emulator test](https://github.com/vercel-labs/zerolang/blob/523dc7471ff62e69ec4bed3e393d6028bac86627/packages/zl-emu/test/core.test.ts#L427-L433)
sets both needle and offset. The [x86-64 proof card](https://github.com/vercel-labs/zerolang/blob/523dc7471ff62e69ec4bed3e393d6028bac86627/catalog/core/find_byte@0.0.0/x86_64/proof-card.md)
reports 21 code bytes and no benchmark. See the [catalog](https://zerolang.ai/docs/catalog)
and [benchmark methodology](https://zerolang.ai/docs/benchmarks).

Reuse the window contract and boundary cases. Keep the newline test inside
the [LOG framing loop](../examples/log-analysis/kernel.anvl#L19) and the
[CSV validation loop](../examples/csv-to-jsonl/application.anvl#L229).
LOG still copies content into the line buffer. CSV still checks UTF-8 and
collects fields. Both must resolve a trailing CR when the next chunk arrives.

A separate scalar LF search reads every byte up to and including each LF.
Revisiting just the content would add 30,010 byte visits for
[10,000 CSV rows](../experiments/log-cli-001/live-cli/csv_tests.py#L62)
(40,011 bytes, 10,001 LF) and 203,800 for
[4,096 shuffled LOG groups](../experiments/log-cli-001/live-cli/worker_tests.py#L540)
(207,896 bytes, 4,096 LF). These counts model two passes. They do not
predict elapsed time. Reconsider a fused scan if it can also replace existing
work. Compare complete parsers on held-out inputs in randomized paired runs,
separate cold launches from warm calls and include helper bytes in package
size. No Zero leaf timing is available here.

### Goose parallel loops

Reviewed 2026-12-22 at `6a4acbf`. The [Goose loop guide](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/docs/parallel_loops.md)
describes `simd for` on one thread, `par for` across threads and
`par simd for` combining both. Reuse the checks for disjoint writes and
the masks that switch off finished lanes. Goose permits any failing
iteration to report an error. Regrouping a checked sum can change where
it overflows. Goose currently leaves SIMD reductions to the C compiler.

The author's [December 19 results](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/bench/spmd/RESULTS.md)
give best kernel times on one Ryzen 9 9950X3D core under Windows 11
(three interleaved rounds of 15 repetitions). Plain and SIMD loops used
the same flags. With clang-cl `/O2 /arch:AVX512`, Mandelbrot went from
89.7 to 12.7 ms (reported 7.04×) and particles from 68.1 to 31.9 ms
(2.13×). Clang’s faster particle run used `/O2 /arch:AVX2`, 33.8 to 29.1 ms
(1.16×). MSVC `/O2 /arch:AVX512` regressed from 30.2 to 35.5 ms.
Goose’s [particle kernel](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/bench/spmd/kernels/particles.goose)
uses 3D floats, gravity and damping. [ANVL’s kernel](../examples/basics/bench/kernels/particles/particles.anvl)
uses 2D integer motion. These timings apply only to Goose. We did not run
Goose locally.

For native lowering (F04/F06, B2), extend the approach in ANVL's
[guarded ASCII scan proof](../crates/anvl-native/src/shared/native/codegen/scan/proof.rs)
and [scalar controls](../crates/anvl-native/src/shared/native/codegen/scan_tests.rs).
Try the [particle loop](../examples/basics/bench/README.md#goose-loop-comparison)
only if inactive lanes cannot fault or write and scalar first-error order
is preserved. Keep the original loop when those facts are unknown.

### Jolt build and launch costs

[Jolt v0.3.0](https://github.com/isthisben/jolt/tree/v0.3.0) is a single-file
Apple Silicon compiler. Its [source](https://github.com/isthisben/jolt/blob/v0.3.0/selfhost/jolt.jt)
checks types, emits reachable ARM64 code, builds a Mach-O image, signs it
ad hoc and publishes it in one process. The build still resolves imports
and lays out the image. The programmer is responsible for pointer lifetimes
and dynamic array indices. ANVL keeps its ownership, bounds and overflow checks.

Recomputed on December 26 from the author's Apple M5 Pro samples. These are
external medians, with no local macOS run.

- [Eleven cold project builds](https://github.com/isthisben/jolt/blob/v0.3.0/bench/results/m5-pro.json)
  took 2.284 ms with Jolt and 300.312 ms with Blood 0.0.22 in release mode.
  OS caches stayed warm. The timed run followed a correctness run and combined
  Fibonacci, a sieve and Mandelbrot. Jolt took 165.710 ms and Clang with
  `-O2` took 161.275 ms. The 131× ratio concerns that build alone.
- [Twenty-one self-builds](https://github.com/isthisben/jolt/blob/v0.3.0/bench/results/m5-pro-selfhost.json)
  took 3.409 ms each at the median. The recorded hashes of stages 2 and 3
  match at 85,376 bytes. For ANVL, also change a source construct and require
  a changed answer so that copying the previous image cannot pass.
- [Watch builds](https://github.com/isthisben/jolt/blob/v0.3.0/bench/results/m5-pro-vault.json)
  took 0.683 ms. The first frame signal took 227.901 ms from build start.
  [First and repeat launches](https://github.com/isthisben/jolt/blob/v0.3.0/bench/results/m5-pro-startup.json)
  took 227.885 and 4.675 ms to readable output for Jolt, 235.796 and
  4.284 ms for Clang. This comparison cannot explain a Windows delay.

For [ANVL development](../examples/basics/bench/README.md#optional-jolt-comparison),
compare an unchanged build with a real edit, then launch identical bytes
twice under fresh isolation. Separate external linking from SDK admission,
packaging and launch. Windows direct runs overlap the trusted launcher with
linking. Compute the unshared interval per sample before taking medians.
It measures overlap, not the speedup of a replacement linker. A faster path
must preserve ABI, hardening, integrity checks, authority and first failures.
Keep self-hosting and the current backends in place during measurement.

#### Windows development probe

December 26, 2026. Windows 11 x64, compiler at `3907d3f` with the isolated
item 44 array changes, CLI SHA-256 `25e4e54b9c04ab27d632ec712a9b5f7f99dfaeddb19ebae2ec4f7754d842d5ef`.
Six alternating edits per program used the same development session with
`--native --native-opt none`. Each edit was followed by an identical request.
Every fresh package was read to verify the source and parent, moved to a new
path and launched twice with fresh isolation. Compare medians in ms.

| Program | Edit build | Unchanged build | First launch after edit | Repeat launch | Paired launch saving | Edit through first result |
|---|---:|---:|---:|---:|---:|---:|
| Quickstart | 177.67 | 101.69 | 238.40 | 181.71 | 59.32 | 418.79 |
| 1,000 helpers | 341.55 | 123.70 | 381.12 | 351.29 | 40.84 | 721.89 |

All edits relinked. All unchanged requests reused the link. Each large edit
compiled two bodies and reused 999. Results alternated between 43 and 42,
or 496201327 and 496563360. All edited packages ran faster on the second
launch, but the largest edit through first result took 1,321 ms.
A wrong type, occupied destinations and a truncated package were rejected.
The stale-answer control failed as intended.

Separate profiled direct runs took 265.16 and 464.69 ms through exit.
Their median links took 58.07 and 58.05 ms, of which only 1.64 and 1.91 ms
respectively fell outside launcher time at the median of paired intervals.
The launcher waits for link success. Overlap alone cannot distinguish
waiting from useful work. A direct run produces no deliverable.

A second block profiled four edits per program and the identical requests
that followed them. The packaged edit link took 51.70 and 55.08 ms.
All unchanged links measured zero, while SDK verification still took
66.13 and 69.76 ms. In the larger program the median repeat launch after
an edit took 353.32 ms. Parsing, resolution, type checking, semantic graph,
source metadata, elaboration, SSA and shared lowering with verification
accounted for 159.85 ms summed per run. The isolated child took 161.05 ms
including 0.31 ms of program work. Do not add nested stages.

Prioritize testing reuse of an admitted program inside one development
session. Compare against a fresh check after changes to source, dependencies,
target, SDK and policy. Require identical answers, diagnostics, budgets and
fresh worker isolation. An unchanged file on disk alone proves none of these.
No change to the trust boundary or measured replacement linker is claimed.

### Incremental build and bootstrap trials

F418 recorded successful Windows full check/test and paired-build runs, and
Ubuntu check/test smoke and paired-build runs, including the expected negative
controls. Check and build reuse body checks and SSA verification in one process.
Eligible no-I/O tests reuse exact-file, exact-source passes. Builds still lower,
emit and link a new package. The trials below extend this bounded [session driver](../examples/basics/bench/session.py).
They are candidate experiments under [0052](../spec/decisions/0052-build-modes-and-cache-correctness.md).

| Primary design reference | Bounded ANVL trial | Rejection control |
| --- | --- | --- |
| [Blood instance signatures and body stamps](https://github.com/anomalyco/blood/blob/8d4570afc8ee7f4527392a1c7aedda5bb6741da6/compiler/emit/dev/contract.blood#L95-L115) and [delta checks](https://github.com/anomalyco/blood/blob/8d4570afc8ee7f4527392a1c7aedda5bb6741da6/compiler/emit/dev/delta.blood#L119-L146) distinguish identity, calling convention and dependencies. | Test stable development slots independently of the order of content hashes. Keep the complete verified body and its emitted inputs as reuse criteria. | Swap same-signature callees with distinct answers. Reject stale targets, panic sites, debug lines and any mismatch with fresh code. |
| [Blood explains shard misses](https://github.com/anomalyco/blood/blob/8d4570afc8ee7f4527392a1c7aedda5bb6741da6/compiler/emit/shard/history.blood#L121-L145). | Separate edits from movement, changed debug or panic metadata and unknown misses when profiling ANVL. Measure code generation, linking and packaging independently. | Diagnostic history must never authorize reuse. Removing it must preserve answers, errors and hit decisions. |
| [Rust red/green queries](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html) validate dependencies and compare recomputed query results. | Bind resident lowering reuse to complete recorded inputs. Compare private-body edits with interface, effect and layout edits in the paired workload. | Change a callee while retaining caller bytes and timestamps. Require fresh equivalence of diagnostics, SSA and admission with the original lowering path. |
| [Zig 0.16 incremental updates](https://ziglang.org/download/0.16.0/release-notes.html) narrow reanalysis and distinguish bitcode construction from LLVM object emission. | Count rechecked and lowered functions, then time native lowering, debug metadata, object emission and linking separately. Try avoiding redundant lowering only within a proven unchanged dependency closure. | Changed nominal context or source locations must recheck affected work. Report over-invalidation and compare the final artifact to a fresh build. |
| [Go build IDs](https://go.dev/src/cmd/go/internal/work/buildid.go) distinguish the identity of inputs from the identity of produced bytes. | Test a process-local exact object or link-result key including compiler, target, profile, verified inputs, debug facts and SDK/link inputs. Verify content separately and include validation cost. | Mutate the target, SDK, debug inputs or one object byte. Require a miss or rejection and a fresh complete build. |
| [GCC precompiled headers](https://gcc.gnu.org/onlinedocs/gcc/Precompiled-Headers.html) require matching context, and [Clang AST files](https://clang.llvm.org/docs/PCHInternals.html) load declarations on demand. | Measure whether resident verified metadata can avoid repeated materialization in the existing single-source profile. Keep completeness and memory costs visible. | Alter an observed type, declaration or compilation option and request a previously unused declaration. Fresh lookup, diagnostics and layout must agree. |
| [LLVM ThinLTO](https://clang.llvm.org/docs/ThinLTO.html) uses module summaries for cross-module analysis before parallel backends and supports an incremental backend cache. | Test whether a small closed lowered component has sufficient dependency and relocation information for independently reusable object emission. Measure relinking and packaging too. | Cross-component call, layout, generic instantiation or linker input edits must invalidate dependent objects. Use the whole-program path when summaries are incomplete. |
| [Go test input IDs](https://go.dev/src/cmd/go/internal/test/test.go) track observed inputs. [Blood verdict context](https://github.com/anomalyco/blood/blob/2d107f137191b2c89b36998034017627a48fbf34/compiler/drive/test_run/verdicts.blood) distinguishes pure VM tests from native contexts. | Experiment with dependency-aware no-I/O test reuse under the existing effect restrictions. Compare actual executions, hits, recomputed hits and omissions. | A helper edit breaks the unchanged caller, while an unrelated pass remains valid. Reject external or unknown inputs, effect changes and any differing fresh verdict. |
| F418 paired launches of byte-identical packages showed different elapsed times on Windows. | Repeat matched launches, attributing source recheck, staging, isolation setup, worker execution and waits. Report same-host ranges and parent plus worker costs. | Retain exact answers, failures, admission and containment. Missing termination evidence fails the sample. Keep build and executable timing separate before pairing. |
| [Rust bootstrap stages](https://rustc-dev-guide.rust-lang.org/building/bootstrapping/what-bootstrapping-does.html) progress from a previous compiler to successive self-compiled stages and a repeat-stage check. | Extend the existing [ANVL scanner/parser comparison](../examples/bootstrap/README.md) with an edit, retained caller and independent Rust results. Measure equivalent outputs and costs before the next component. | Require exact token spans, parsed nodes, malformed diagnostics and authority refusal. Retain the Rust recovery compiler, stage convergence and diverse-compilation gates under [0046](../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md). |

Blood's [ownership guide](https://github.com/anomalyco/blood/blob/8d4570afc8ee7f4527392a1c7aedda5bb6741da6/docs/guide/ownership.md)
ends loans at final use and scopes mutation conflicts to callee changes.
Its [liveness solver](https://github.com/anomalyco/blood/blob/8d4570afc8ee7f4527392a1c7aedda5bb6741da6/compiler/own/bits.blood#L119-L140)
uses bitsets and compact adjacency, while [summary solving](https://github.com/anomalyco/blood/blob/8d4570afc8ee7f4527392a1c7aedda5bb6741da6/compiler/own/sig/scc.blood#L606-L609)
distinguishes nonrecursive members from recursive groups requiring convergence.
If profiling attributes cost to ownership or liveness, trial those representations
and verified summaries for direct acyclic calls first. Keep recursive groups
on the full path until group summaries are verified. Invalidate dependents
when consumed signature or ownership facts change. Extend ANVL's existing
[body, SSA and native reuse checks](../crates/anvl-elaborate/tests/build_session.rs)
with private-body and signature edits retaining caller text. Require independent
answers, `--verify-reuse`, fresh object agreement and an alias violation that a
stale summary would admit. Preserve diagnostics, limits, safety and isolation.

The [Buk and Blood two-source trial](languages/buk.md) separates a declared
access bound from the inferred origin of a result. For ANVL, keep borrows
non-escaping: change a parameter mode, check both direct and function-value
users, and retain an unrelated body only when its own inputs still match.
Public facts sufficient for binding do not establish machine-code equality.

Use the current complete compilation path for unknown dependencies or rejected
cache entries. Keep the whole-program fresh bypass and recompute-and-compare,
independent expected answers and existing verification gates. Respect the
CI-only write boundary for proposed shared definition caches in 0052. Measure
the costs of misses, validation and repeats before proposing adoption.

#### Forge and builds across worktrees

[0xtlt/Forge](https://github.com/0xtlt/forge/blob/9b8f6f69b450e257a6063821fdaf06c51590d354/docs/architecture.md#L5)
combines a Rust MIR backend with a Cargo wrapper and a shared artifact store.
It is unrelated to the FORGE interoperability application.
In its [second-checkout report](https://github.com/0xtlt/forge/blob/9b8f6f69b450e257a6063821fdaf06c51590d354/docs/benchmarks.md#L24),
Forge rebuilt zero units in 0.17 s versus Cargo's 7.11 s.
Its [four different edits](https://github.com/0xtlt/forge/blob/9b8f6f69b450e257a6063821fdaf06c51590d354/docs/benchmarks.md#L352)
took 1.92 s versus Cargo's 0.57 s. Treat these as upstream results on
different workloads. Separate restoration, compilation and linking using
[LLVM and store-off controls](https://github.com/0xtlt/forge/blob/9b8f6f69b450e257a6063821fdaf06c51590d354/docs/cli.md#L34).

In the [worktree trial](../examples/basics/bench/README.md#worktree-benchmark),
keep output directories independent. Test a shared CPU budget and reuse
of verified intermediate results before considering new code generation
or identical-function folding. Normalize only paths proven irrelevant.
[Embedded paths and build-time inputs](https://github.com/0xtlt/forge/blob/9b8f6f69b450e257a6063821fdaf06c51590d354/docs/ci.md#L75)
can bind output to one checkout. Change a dependency, target, SDK or
compiler and require a miss when it matters. Preserve Decision 0052's
CI-only shared definition writes and recompute-and-compare checks.

#### Pulse and compiler throughput

Following his [initial Pulse report](https://x.com/LukeParkerDev/status/2136389857496948837),
Luke Parker [reports an uncached build](https://x.com/LukeParkerDev/status/2136598045534093412)
of the Blood compiler on a fanless 10-core Apple M4 MacBook Air with 24 GiB.
Development time fell from 45.9 s with Blood 0.0.22 to 824 ms with Pulse.
Peak memory fell from 9.84 GiB to 902 MiB. Release builds took 96.2 s and
4.85 s respectively. In a separate test, the Pulse release build of bsqlite
reportedly ran 1.14× slower than Blood’s. The [80 ms monorepo post](https://x.com/LukeParkerDev/status/2135596130901823762)
has separate, unverified scope. We could not verify a public implementation
or reproduce these figures. The following ideas are ANVL experiments.

The [ANVL profile](#faster-builds-and-proved-optimizations-2026-12-25)
measured 300 ms checking and lowering versus 54 ms generating development
code. Profile the shared front end and fixed costs first. Measure elapsed
time, CPU and live memory from scanning through
self-build as stages become runnable. Count reachable, checked and emitted
definitions separately. Look for repeated passes, large intermediate forms
and copies. Only investigate direct development code generation or a smaller
runtime if those costs dominate. Compare diagnostics, fault controls,
answers, artifact bytes and execution time without relaxing checks. Keep
cache-free, resident, [cross-worktree](../examples/basics/bench/README.md#worktree-scaling)
and optimized release results separate.

#### Windows package launch

On Windows, test a [startup hypothesis](https://lukeparker.dev/your-app-feels-awful-on-windows/)
with process traces. Separate creation from subsequent execution for a
fresh file and repeated launches of identical bytes at one path. Timing
alone does not identify the cause. Keep security controls unchanged.

At `999568d`, four alternating pairs of byte-identical 1,000-helper first-edit
packages took a median 868 ms through the checked answer when moved after
verification and 848 ms when moved first. The median paired saving was only
6.5 ms (range −5.8 to 108.2 ms). Both orders still spent over 230 ms each
on the median read and process creation. Two 32-helper pairs saved 14 ms
on median. These small samples do not justify reordering. Compare fresh
files with the same authenticated package at a stable path under fresh isolation.

#### Blood and direct native code generation

[Kit Langton’s December 29 chart](https://x.com/kitlangton/status/2137975861542625431)
reports a 13.8:1 ratio of retired instructions (Clang `-O2` to Blood) for
the backend alone when compiling SQLite from the same LLVM IR. It does not
measure elapsed build time. [Lowering directly from Blood IR](https://x.com/kitlangton/status/2137975863836844540)
was proposed for later. Its benefit is unmeasured.

ANVL’s provisional [Cranelift dev backend](../spec/decisions/0053-cranelift-dev-backend.md)
already emits objects from verified shared lowering. The experimental Rust LLVM
adapter turns [that same form](../spec/decisions/0054-shared-native-lowering.md)
into LLVM text for Clang. The [bootstrap prototype](../examples/bootstrap/README.md#compare-the-compiler-stages)
also sends LLVM text to Clang, but its [ANVL-written emitter](../examples/bootstrap/llvm.anvl)
starts from compiler steps. Measure the text round trip on each path.
Carry ownership, borrowing, range, type and layout facts through verification.
For example, reuse an array buffer only if no live snapshot needs its old contents.
Only propose an ANVL-written direct object emitter if the
[comparison](../examples/basics/bench/README.md#proposed-native-code-generation-comparison)
shows a material remaining cost. Require owner approval before prototyping.
Keep LLVM as a control and recovery path.

#### Typed bootstrap labels

After [self-host typing](../PLAN.md#complete-self-hosting-first), try a simple
generator first. Compare it with deterministic, on-demand generation from
typed cases. Inspiration comes from [geistgrail](https://x.com/geistgrail/status/2136658868793213329)
and [Swift SE-0389](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0389-attached-macros.md).
This trial grants no host effects, runtime reflection or macro approval.

Match all 95 [parser](../examples/bootstrap/parser.anvl) lines byte for byte
from 87 [syntax kinds](../spec/syntax-kinds.json) and eight
[operator type families](../spec/operators.json) (`type_families`). Match all
80 [lexer](../examples/bootstrap/lexer.anvl) labels from the
[lexical tables](../spec/lexical.json). Omitting the eight families or
mislabeling all six trivia kinds as tokens must fail. Change one input and
require affected labels to regenerate exactly as in a clean build. Leave
unrelated labels alone and keep the simpler generator unless measured edit
cost improves.

### Complexity regressions in the bootstrap front end

Use the 17-post review as leads for the [self-hosting plan](../PLAN.md#complete-self-hosting-first),
not verified ANVL results. [Infer Cost](https://fbinfer.com/docs/checker-cost/)
uses value ranges and control flow to bound work. [Resource Aware ML](https://www.cs.cmu.edu/~janh/assets/pdf/HoffmannAH12a.pdf)
shows how to express bounds using several input sizes. Neither establishes a
bound for ANVL. Start with an advisory comparison of two revisions:

- **Trace the cause.** From [parse](../examples/bootstrap/parser.anvl) through
  [next_token, identifier and at](../examples/bootstrap/lexer.anvl) to
  [scalar lookup](../crates/anvl-runtime/src/text.rs), name the changed span,
  path, callee and assumptions. Track source bytes, scalars, tokens, lookahead
  distance and errors separately. A backward lookup can restart decoding.
  Count scalars revisited, not just calls or loop depth.
- **Label each resource separately.** Give a proven upper bound only with
  its derivation, cost model and preconditions. For measured growth show
  raw counts and ratios at N, 2N and 4N, repeats, confidence and confounders.
  Otherwise say unknown and name the missing fact. Separate operations,
  allocations, bytes copied and peak live space. Measure diagnostic work
  separately on rejected inputs. Report the advisory's own edit latency
  and false alarms. A looser upper bound alone does not establish a slowdown.
- **Try to fool it.** On N successive scalar positions, replace one forward
  sweep with a restart at each position: linear work becomes quadratic
  (N visits become N(N+1)/2). Require
  the same answers and flag the callee even with unchanged caller text.
  Nested scans of disjoint runs still total N; searching the fixed Unicode
  table adds bounded work per lookup. Neither alone warrants a quadratic
  warning. Leave an opaque callee unknown. Invalidate dependent summaries
  on body, target, cost-model or assumption changes; compare with fresh
  analysis under [0052](../spec/decisions/0052-build-modes-and-cache-correctness.md).
  Estimates never discharge checks, reduce charges or authorize reuse.

#### Controls worth carrying forward

These are author reports and proposed comparisons, not a language ranking.

| Lead | What would invalidate a result |
| --- | --- |
| [Ultra](https://github.com/leostera/ultralang): pinned seed, stage fixed point, deterministic simulation and rollback. | Replay a seeded fault and restore the prior state. Matching stages alone cannot replace independent diverse compilation or Rust recovery. |
| [Truss CRC partitions](https://github.com/finiteloop/truss/blob/main/library/hash/crc32/README.md) and [Metal's weak specification](https://parkerhunt.me/projects/metal-lang/). | Try empty chunks and cuts inside UTF-8 on a streaming reader. Agreement across partitions still needs hand-derived spans and failures: a consistently wrong answer can satisfy a weak property. |
| [Unison identities](https://www.unison-lang.org/docs/the-big-idea/), [Relax on demand](https://github.com/makepad/relax), [ThinLTO summaries](https://clang.llvm.org/docs/ThinLTO.html) and [Mk queries](https://github.com/zerodayokay/Mk-Lang). | Compare a rename, a changed dependency and a newly reached path against a clean build. Include deferred first use, linking and stale diagnostics in incremental costs. |
| [NoCompiler](https://github.com/nocompiler-dev/NoCompiler/blob/main/docs/specification/equivalence.md) makes approximate FP comparison opt-in. [Rattle's Wasm emitter](https://github.com/research-ag/rattle-wasm/blob/f31d88ce6df3704e73120a0ddd76fcb80bd4719e/rattle/tools/wasm/README.md) is outside its proof. | Keep ANVL observations exact. Test emitted results, faults and refusal independently of source proofs. |
| [Convex](https://github.com/waynesutton/new-langs-on-convex) reports 435 cases, including Ship and Alang. The supplied review lists Rattle as untimed in the [Aho–Corasick and B+ tree comparison](https://metacortex.engineer/post/blood-vs-goose-rattle/). | Do not rank actions against mutations on different machines or score missing runs. Hold out queries, match safety checks, flags and AVX2 availability, and call C# versus Blood a tie when noise covers the difference. |
| [CleverNet](https://github.com/cleverlang/clevernet/blob/main/BENCHMARKS.md) varies responses. [Kujo pong](https://github.com/kujolang/kujo/blob/2c744b8b080007c05d5110090cd67505f7b97e37/benchmarks/http-pong/README.md) counts 783 file bytes, including 610 bytes of instructions. | Verify actual replies and separate code from whole files. For [Rex/Lua](https://x.com/mitchellh/status/2135824068561801706) interactions count allocations per action. Compare Rust editing ergonomics by repair effort; report the [user outcome](https://outcomedrivendevelopment.com/) separately from the cost to build and maintain its tools. |

### Common task research

Keep [self-hosting first](../PLAN.md#complete-self-hosting-first). These external
reports suggest [checks for existing work](../examples/basics/app_feedback/README.md#checks-for-the-existing-priorities).
Only the questions and controls carry over. No upstream code, timings or
proofs count as ANVL results.

- **What did the proof establish?** [Zerolang PR 1024](https://github.com/vercel-labs/zerolang/pull/1024)
  ([lead](https://x.com/ctatedev/status/2136967955498082626)) models Wasm Relaxed SIMD
  multiply-add results as opaque in SMT. Proving that an operation cannot trap
  leaves its numerical result open. For binary32, try `(1 + 2^-13) × (1 - 2^-13) - 1`.
  Fusing gives exactly `-2^-26`. Rounding the product first gives 1, then
  `+0`. Reject `+2^-26` even on a trap-free path. Apply this two-answer test
  only to a relaxed contract. Keep ANVL's exact checks.
- **What could a change report miss?** [Bandage v0.2.0](https://github.com/anveld-dev/bandage/blob/v0.2.0/README.md)
  ([lead](https://x.com/BitByBen/status/2137007235276718153)) can show new findings,
  import cycles and changed functions no test reaches. A single call can
  keep several namesakes alive in its analysis. The authors report missing
  884 of 1,237 definitions Blood's compiler marked dead in Blood 0.0.23.
  Use such reports to guide inspection only.
- **Which workloads transfer?** [blood-bench](https://github.com/javierbits/blood-bench)
  ([lead](https://x.com/javierbits/status/2136755164153348216)) compares Blood, Rust,
  C, C# NativeAOT and AArch64 assembly on Arm Linux. It covers decimal
  parsing, `u64` sorting, CSV aggregation, JSON parsing and serialization,
  and HTTP keep-alive. The [common task comparisons](../examples/basics/bench/README.md#common-task-comparisons)
  should separate checked input from sentinel or unsafe variants.
- **Where does a service requirement surface?** Blood's [effects guide](https://github.com/anomalyco/blood/blob/dev/docs/guide/effects.md)
  ([lead](https://x.com/QIM957/status/2136878948260933842)) describes roots providing
  services that helpers need. Trace ANVL's declared effects and explicit
  host grants separately. Declaring an effect grants no access.
- **Which edits make mutation visible?** Blood's [language guide](https://github.com/anomalyco/blood/blob/dev/docs/guide/language.md)
  ([lead](https://x.com/kitlangton/status/2137013421124288614)) permits reassignment of
  locals and marks mutable arguments with `mut`, implicit for a dot receiver.
  Compare repair effort with ANVL's `let`, `var` and explicit `inout`.

## Integration candidate view

The active [language-learning campaign](../experiments/process-018/language-campaign.md)
deepens these routes with source-backed strengths, weaknesses, overlap, improvement
hypotheses and interaction reviews. The completed C5 handoff above now prioritizes
the findings; the following table remains a candidate view. The [C2 map](feature-design-evidence-audit-2026.md#campaign-reconciliation-and-interaction-map--2026-09-29)
now reconciles capabilities and interactions; named executed subcomparisons below
do not turn the other candidates into evaluated features.

2026-09-29 navigation synthesis: these are **candidate comparisons**, not approved
features or another implementation queue. Language links hold provenance and
question-specific unknowns; F rows in the inventory own ANVL support, the batch
audit owns consumer gates, and linked decisions/results own actual dispositions.
The dated follow-through below links a bounded witness result. Existing accepted mechanisms
remain controls; a proposed extension can end in reuse/library/interop/defer/decline.

| Shared capability | Language records to consult | Current handling and next discriminating evidence |
| --- | --- | --- |
| Calls, iteration and density: F07-F09, P09 | [Gleam](languages/gleam.md), [OCaml](languages/ocaml.md), [Python](languages/python.md), [Ruby](languages/ruby.md), [Kotlin](languages/kotlin.md), [APL](languages/apl.md) | Candidate, B3/B8 before callable/call-resolution freeze. Compare ordinary calls/options records/loops against labelled calls, flattened callbacks and pipelines; include capture, evaluation order and total repair/token cost. |
| Typed data boundaries and generated adapters: F05/F16/F28/F30/F32, P05 | [Gleam](languages/gleam.md), [TypeScript](languages/typescript.md), [C#](languages/csharp.md), [Scala](languages/scala.md) | Candidate, B2/B7/B8 before serialization/binding claims. Handwritten versus generated/schema-driven validation on identical malformed and valid log records, with independent outputs and size/resource limits. |
| Binary/text processing: F05/F22 | [Gleam](languages/gleam.md), [Perl](languages/perl.md), [C](languages/c.md), [Zig](languages/zig.md) | Candidate, B2/B7 at data/host API review. Library-first baseline versus dedicated notation; independent bytes, truncation/endian/overflow faults and measured cost before adding syntax. |
| Abstraction and reusable APIs: F10-F18 | [Rust](languages/rust.md), [C#](languages/csharp.md), [Java](languages/java.md), [Swift](languages/swift.md), [OCaml](languages/ocaml.md), [Julia](languages/julia.md), [Scala](languages/scala.md), [PHP](languages/php.md) | Candidate, B4 before public abstraction/layout commitments. Two providers plus a two-axis extension; ambiguity, representation escape, code growth and diagnostics. No automatic class/trait/dispatch selection. |
| Ownership, sharing and cleanup: F19-F21, P08 | [Rust](languages/rust.md), [C++](languages/cpp.md), [Swift](languages/swift.md), [Pony](languages/pony.md), [Idris 2](languages/idris2.md), [Bend 2](languages/bend2.md) | Candidate extensions, B5 before memory/cleanup freeze. Retain accepted access rules; compare equal buffer/graph workloads with alias, cancellation, retention and reclamation controls. |
| Tasks, actors and recovery: F25-F27 | [Go](languages/go.md), [Gleam](languages/gleam.md), [Elixir](languages/elixir.md), [Erlang](languages/erlang.md), [Kotlin](languages/kotlin.md), [Pony](languages/pony.md) | Deferred to B5's existing concurrency consumer gate, not CLI scope. Sequential/structured-task/message controls; full queues, lost acknowledgements, restart storms and bounded recovery. Typed messages alone do not establish liveness. |
| Failure and effect composition: F23/F24 | [Rust](languages/rust.md), [Haskell](languages/haskell.md), [Koka](languages/koka.md), [Gleam](languages/gleam.md), [Zig](languages/zig.md), [Effect ecosystem comparison](languages/typescript.md#effect-ecosystem-follow-through--2026-10-01) | Candidate, B6 before failure/effect changes. Preserve Result/closed effects; compare alternatives with literal first-error, cleanup and authority traces. October 1 unrun service-composition follow-through joins B4/F12/F18 wiring, B5/F20 lifetimes, B2/B7/F30 libraries and B8/F34 measured agent benefit; no DI or runtime selection. |
| Staging and domain-specific generation: F15/F28/F29 | [Zig](languages/zig.md), [C++](languages/cpp.md), [Racket](languages/racket.md), [Scala](languages/scala.md), [Bend 2](languages/bend2.md) | Candidate, B6/B9 when real repetition justifies it. Library versus generated source versus extension; expansion bounds, hygiene, build authority, code size and compiler cost. |
| Mechanized assurance: F24/F34, P02/P04 | [Ada/SPARK](languages/ada-spark.md), [Dafny](languages/dafny.md), [Idris 2](languages/idris2.md), [Bend 2](languages/bend2.md), [Lean companion](languages/lean.md) | Existing bounded assurance is separate from pending B10 extensions. Review theorem strength and implementation mapping first; amend Decision 0037 before the proposed new obligation. |
| Tooling, live feedback and AI context: F32/F34, P01/P03/P06/P09 | [Go](languages/go.md), [TypeScript](languages/typescript.md), [Hazel](languages/hazel.md), [Pharo/Smalltalk](languages/pharo-smalltalk.md), [Gleam](languages/gleam.md), [Bend 2](languages/bend2.md) | Candidate, B8 before productivity/live-authority claims. Frozen repair/replay tasks, stale-context negatives, no-extra-context baseline and total time/tokens to a correct result. |
| Host platforms and consumer interfaces: F22/F30/F33 | [Roc](languages/roc.md), [C](languages/c.md), [C#](languages/csharp.md), [JavaScript](languages/javascript.md), [TypeScript](languages/typescript.md), [Gleam](languages/gleam.md) | Candidate, B7 before stable ABI/host contracts. Two adapters for one bounded app; malformed foreign values, lifetime escape and denied permissions. No new backend follows from this table. |
| Packages, identity and migration: F18/F31, P05/P07 | [Go](languages/go.md), [Rust](languages/rust.md), [OCaml](languages/ocaml.md), [Unison](languages/unison.md), [Gleam](languages/gleam.md), [Bend 2](languages/bend2.md) | Candidate, B9 at existing M4/M5/M7/MIG0 gates. Hermetic upgrade/rollback and rename fixtures; test identity, compatibility and authorization separately. Existing Decision 0016 stays governing. |

The October 1 [Effect reliability/testability extension](languages/typescript.md#reliability-and-testability-follow-through)
cross-links these existing data, failure, task, host and tooling comparisons:
virtual-time versus real-clock controls; handwritten versus shared-schema
adapters (P07); explicit retry loops versus policies; structured task/stream
lifetimes; trace context; and validated/redacted configuration. It records seven
consumer gates, independent oracles and resource/security counterexamples.
All seven comparisons are unrun; this is not part of the completed campaign below.

The October 1 [Convex ecosystem comparison](languages/typescript.md#convex-ecosystem-follow-through--2026-10-01)
adds concrete platform alternatives to the existing failure, data, host, package
and tooling rows: managed-operation separation, reactive dependencies, serializable
transactions, atomic job scheduling/durable steps, isolated persistent components,
checked API schemas and agent inspection. Its seven comparisons and bounded
results-service handoff are unrun. Reuse P02/P03/P06/P07 and B2/B4-B9 gates;
do not replace the earlier lock-baseline result or infer durable recovery from
compiler-service evidence. No platform dependency or core-language adoption follows.

The October 1 [application ecosystem deep dive](../experiments/process-018/ecosystem-comparison.md)
deepens ten comparators across eight existing families, not eight new feature
tasks. Its owner/gate table routes composition (ZIO/Cats Effect), durable work
(Temporal/Restate), transactions (SpacetimeDB), synchronization (Zero), actors
(Orleans), application models (Encore), incremental views (Materialize) and build
graphs (Dagger). It retains explicit parameters, transactional job state,
polling/recomputation and ordinary pinned commands as serious baselines. The
research adds failure/evolution/security controls and an inspectable-operation
plan hypothesis; it selects no platform and reports no executed comparison.

The later [TesterArmy e2e follow-through](../experiments/process-018/ecosystem-comparison.md#hybrid-application-testing)
adds a tooling comparison under F32/F34/B8, B7/F24 and B9, separate from the
original eight-family review and the completed language campaign.
Compare scripts, live agent actions and checked replay with the same independent
state checks, required paths and unseen faults. Measure maintenance effort and
cost only alongside detection quality; adaptive execution must not conceal a
regression or reuse an old passing verdict. Execution awaits a real consumer and
scoped authorization; no framework is selected.

### Campaign follow-through: first development obligations

2026-09-29 [B10 assurance/backend review](../experiments/process-018/backend-assurance-review.md)
is complete for finite research/handoff. Failure classification avoids two false
model kills; concrete current graph outcomes expose wrong values hidden by Boolean
policy labels. Keep proofs, tests, exact evidence binding and authority distinct.
The native recorded-only check fails on stale live inputs; requalification comes
before native promotion. Eight handoffs retain direct LLVM, alternative triggers
and scope-gated operational proofs without claiming current target qualification.

2026-09-29 [B9 package/identity review](../experiments/process-018/package-identity-review.md)
is complete for finite research/handoff. Four key policies over eight real ANVL
snapshots separate interface, exact subject, target and observed behavior. Five
checks and two faults expose stale interface-only reuse; six existing replays
separately enforce package identity, source context and current permission.
Eight handoffs retain explicit M4/M5/M7/MIG0 and release experiments, not a solver,
migration IR or general persistent-cache selection.

2026-09-29 [B8 tooling/query review](../experiments/process-018/tooling-query-review.md)
is complete for finite research/handoff. Worklist, fixed finite rules and demanded
checked evidence agree on 4096 small graphs and 22 current source-summary checks.
The worklist remains the whole-analysis baseline; small edit rebuilds favor the
rule table, while per-query snapshot/proof work is costly. Nine handoffs cover
query implementation, impact explanations, holes/context, transactions/recovery,
source density, live tooling and future evaluation. Existing agent results remain
inconclusive; checked graph answers do not establish better human/agent review.

2026-09-29 [B7 host-boundary review](../experiments/process-018/host-boundary-review.md)
is complete for finite research/handoff. Three owned decoder forms pass literal
valid/invalid/input-reuse checks; two faults are caught and 45 measured cells retained.
Reuse removes repeated schema work without consistently beating a fixed decoder.
Eight current host replays preserve grant/revocation/effect-prefix boundaries,
not current OS-isolation certification. Prefer library-owned codecs; consider
plans for variable schemas and generated bindings at repeated foreign signatures.
Views/native callbacks require explicit target/lifetime/authority contracts.
The nine-row handoff specifies owners, prerequisites, acceptance, approvals and
reopen triggers; no general reflection, public ABI or support promotion follows.

2026-09-29 [B4 abstraction/types review](../experiments/process-018/abstraction-review.md#b4-disposition-and-prioritized-development-handoff)
is complete for finite research/handoff. Two private grouped-log query providers
support direct, generic, borrowed-dynamic and explicit-dictionary clients with
the same literal behavior. Six invalid clients reject; two signature-correct
behavioral faults are caught. All 240 query samples and four client fixtures pass,
but timing/footprint observations do not select a universal mechanism.

**Ordered development:** first qualify actual public ANVL interfaces and valid/
invalid cross-module clients (the existing public-export boundary still rejects;
still true at a7f55af for public records and enums);
then compare constrained source generics/explicit wiring at the real library
consumer. Runtime dispatch needs its own heterogeneous/lifetime/ABI contract.
Methods/extensions, inheritance, broader structural/union typing and advanced
relations remain consumer-gated alternatives, not discarded ideas or adopted
features. The dossier's eight F10-F18 handoff rows specify owners, dependencies,
approval/acceptance and reopen conditions, including B5/B6/B7/B8/B9/B10 interaction
work. A behavioral conformance corpus complements interface shape and identity.

2026-09-29 [B3 callable/iteration/API review](../experiments/process-018/callable-screening.md#b3-research-synthesis-and-review-disposition--2026-09-29)
is complete for research/handoff, not feature implementation. Its ordered work is:

| Disposition / priority | Existing owner, prerequisite and gate | Acceptance and reopen |
| --- | --- | --- |
| Retain direct calls, loops and explicit options records | B1/B3 and current LOG-003/004, accepted Decision 0025 | Once-only written order, first-error and no successful invalid prefix; current ANVL record test passed. Reopen on an unmet real API need or counterexample, not foreign feature count. |
| Library-first scoped callable candidate; defer escaping adoption | B3 with B4/B5/B6, approved callable proposal and admitted implementation before lifetime/ABI freeze | Separate capture ownership, invocation capability/count, escape, effects and dispatch/layout; zero/one/many calls, invalid escape/consumption and release. Reopen on actual callback port or measured cost; no source callables approved here. |
| Explicit consumption policy before pull/push/buffering choice | B3/B5/B6 and LOG-005, actual streaming API before qualification | Unequal streams, stop, first failure and cleanup histories with retained/adaptation costs. Three host survivors passed 120 samples; eager failed this logical read-history contract, not every batch workload. Reopen on independent demand or retention needs. |
| Defer labels/defaults/compact-view selection | B3/B8/P09 after call semantics and before notation/productivity claims | Equal behavior, once-only order, default sharing and ambiguity, then total verified-task costs. Options records remain baseline; no ergonomic benefit inferred from shorter text or overlapping host timings. |

The dossier retains source-version limits, implementation inspection, literal
oracles, negative controls, raw results and downstream approval gates. No new
feature-support label, default policy or iterator runtime follows from this review.

2026-09-29 [B2 data/libraries review](../experiments/process-018/representation-contract-screening.md#b2-review-disposition-and-prioritized-development-handoff)
is complete for the finite research/handoff scope, not feature implementation.
Its priority order carries the new evidence into existing development owners:

| Disposition / priority | Existing owner, prerequisite and gate | Acceptance and reopen |
| --- | --- | --- |
| Clarify and qualify engine-specific resource profiles first | LOG-003, B1/B5/B10; measured cumulative-reference versus live-SSA difference; before default/full-line support claims | Per-engine just-enough/one-below counters plus complete app results and separate physical memory measurements. Default-budget comparison remains failed; 32 diagnostic cells passed. Reopen on profile failure; changed defaults/cost authority require approval. |
| Library-first bounded UTF-8/JSON/text | LOG-003 then LOG-004/005, B2/B7; scalar validity, byte access and owned retained keys before public decoder/host API | Literal malformed/escaped/duplicate/byte-limit cases, every split point, validation before filters and buffer-reuse lifetime controls. No implicit normalization or float coercion. Reopen on a real correctness/copy-cost problem. |
| Retain replaceable grouping implementation | LOG-003, B4 and LOG-005; actual admitted ANVL storage before API freeze | Reuse sorted-vector/tree/hash-then-sort findings and capacity/overflow/error-order oracles; measure actual workload and allocator failure. Reopen on cardinality/key-shape/output changes, not a universal winner claim. |
| Defer extra decimal/bigint/regex/array syntax selection | B2/B7/P07 at an unmet numerical/search/binary consumer, before public API/ABI | Same scale/rounding/range/bytes and explicit complexity bounds for library/manual/generated alternatives. No current LOG need; new dependency or semantics requires approval. Reopen on an unmet workload. |

The linked review retains primary-source/version limits, worked falsifiers, the
stopped comparison, narrower replay and downstream B3-B10 interactions. It does
not convert source-backed hypotheses into implemented or qualified features.

2026-09-29 B2 follow-through: the [bounded grouping study](../experiments/process-018/array-screening.md#executed-b2-grouping-results)
compares sorted vector, ordered tree and hash-then-sort against identical results,
capacity and overflow behavior. All 180 measurement rows passed after fail-first
tests and two semantic fault controls. Hash-then-sort used more requested memory
but had lower median time at 4096 groups; small/long-key cells favored other choices.
This is one Rust host experiment, not ANVL application performance or a universal
winner. **Disposition:** retain the simple source baseline; keep representation
replaceable behind a shared collection API; compare the real ANVL implementation
before API freeze. Owner B2/LOG-003, with B4 for abstraction and LOG-005 for full
qualification; prerequisite source/admission/budget work remains. Reopen on changed
key shape/cardinality/output frequency or observed cost. New API/semantics still
needs approval; no automatic hybrid or new primitive is selected.

2026-09-29, [CLU/OCaml/Rust/Gleam screening](../experiments/process-018/callable-screening.md).
This is an incremental handoff, not completed C5 reconciliation or new feature
approval. Six Rust runtime witnesses passed; a false exactly-once assumption and
two invalid programs were rejected. No cross-language speed, memory or productivity
winner was measured. Source facts and detailed limits stay in language records.

| Priority / disposition | Owner and prerequisite | Acceptance and approval / reopen boundary |
| --- | --- | --- |
| Retain current access/evaluation semantics | B1/B3, accepted Decision 0025; no new source syntax prerequisite | Any future compact/labelled lowering must preserve once-only source-order effects. New semantics require owner approval; reopen on an actual accepted-contract counterexample. |
| Reuse one abstraction boundary | B4, current records/visibility; real two-provider library consumer before public interface freeze | Reject representation escape while accepting required public type relationships. Add a richer mechanism only when the baseline fails the port; do not separately implement CLU, OCaml and Gleam versions of encapsulation. |
| Compare callable/iteration mechanisms | B3/B5, admitted source callables/capture and equal-contract candidates | Zero/one/many calls, two-stream lockstep, early exit, escape and retained-resource traces must distinguish candidates. Freeze budgets/inputs before costs; public callable/lifetime changes require approval. |
| Preserve explicit failure/cleanup obligations | B6/B5 before desugaring or API freeze | Literal first-error and cleanup traces, including an unused owned callback. No automatic transplant of another language's exception policy; reopen when a real pipeline cannot express the needed contract. |
| Defer compact-view benefit claim | B8/P09 after callable semantics and frozen repair tasks | Correct invocation/order predictions plus total verified-task cost, not token count alone. New isolated-agent evaluation needs its scoped authorization; no benefit inferred from this source review. |

2026-09-29 second screening: [recovery/live-system dossier](../experiments/process-018/interactive-screening.md)
adds five C1 records and a six-test current-service regression replay. It does not
compare five executed runtimes or close a B batch. Extend the same handoff:

| Priority / disposition | Owner and prerequisite | Acceptance and approval / reopen boundary |
| --- | --- | --- |
| Retain/reuse source-change authority now | B8/P02, current proposal/validation/host-grant/apply path | Six selected existing tests pass including mutated grants, old epochs and checked effects. Reopen on an accepted-contract failure; no confidence/timeout-based approval. |
| Compare recovery choices as data | B6/B8, real repair consumer before API freeze | Explicit error/manual repair versus library choice versus checked data-only proposal; reject duplicate effects, stale suggestions and silent capability changes. New runtime control or authority requires approval. |
| Extend existing cleanup comparison | B3/B5/B6, admitted callable/cleanup candidates | Acquire/fail/release/re-enter and cleanup-failure precedence; no use-after-close or double release. Multishot continuation is unselected, not required by historic precedent. |
| Specify source observations before optimized live tooling | B8/B10, debugger/invalidation consumer | Tail-space/stack-history contract, changed inlined provider, new receiver and cold replay. Rebuild remains baseline; runtime patching/JIT requires separate approval and equal-contract cost evidence. |
| Reuse narrow modules; measure complete port | B4/B7/B9, two-provider application and native adapter | No representation leak or unauthorized initialization effects; compare app/glue plus compiler costs. Richer abstraction only on an actual baseline shortfall; visible low-level imports are not a sandbox. |

All new candidate comparisons remain unexecuted outlines until the dossier's
prerequisites, exact inputs and numeric budgets are frozen. Preserve ordinary
Result/effects, source-order evaluation and direct LLVM. Reopen on the named
consumer or counterexample, not language popularity or attractive historic syntax.

2026-09-29 third screening: [declarative/reactive dossier](../experiments/process-018/declarative-screening.md)
adds Prolog/Datalog-Souffle/Lustre and a six-test current-analysis replay. These
results preserve existing boundaries, not a candidate-engine win or deep-review closure.

| Priority / disposition | Owner and prerequisite | Acceptance and approval / reopen boundary |
| --- | --- | --- |
| Retain bounded analysis now | B6/B8, existing resolver/effect consumers | Six selected existing tests pass, including recursive effects, ungrounded cycles and budget rejection. Reopen an accepted-contract failure; incomplete analysis never becomes accepted partial output. |
| Compare one internal finite-query layer before interface freeze | B6/B8/B9/B10, current analysis consumer; decide execute/defer in its deep review | Rust worklist/recompute versus finite rules versus demanded checked derivations. Equal requested closure; literal graphs, alternate/last-support deletion, stale inputs and negative cycles. Freeze implementations/budgets; dependencies and public semantics need approval. |
| Extend explanation/invalidation obligations | B8/B9/P01/P03, same query and bound rule/input snapshot | Independent premise checks, equal-depth witnesses and explicit truncation/absence scope. Measure complete work and retained metadata; small traces alone do not establish benefit. |
| Defer reactive domain adoption; prepare semantic simulation | B5/B7 with RI-SYNCHRONOUS-DATAFLOW/M6, actual reactive application contract | Sequential state machine versus structured streams versus clock-checked lowering. Literal init/subclock/reset/overflow traces before target timing; old two-board obligation is not closed by simulation. New runtime/syntax requires approval. |
| Reuse exact proof-path accounting | B10, existing bounded assurance and proposed implementation-linked trial | Map theorem premises through passes, decoder, actual entry point and host driver. Vélus's simulation/proved-entry distinction is a counterexample to whole-artifact claims; Decision 0037 scope still governs any new proof execution. |

These future comparisons are unexecuted outlines. A current compiler-analysis
consumer exists; do not defer its finite-fragment decision merely because source
concurrency is absent. Reactive and proof expansions retain their own real gates.

2026-09-29 fourth screening: [array/numerical dossier](../experiments/process-018/array-screening.md)
adds Futhark/Chapel/Fortran. Five host-model witnesses pass; injected destructive
overlap fails the literal snapshot oracle. This is counterexample validation,
not an ANVL feature, foreign-language execution or performance comparison.

| Priority / disposition | Owner and prerequisite | Acceptance and approval / reopen boundary |
| --- | --- | --- |
| Retain numeric/order/alias contracts | B1/B2/B6/B10, current source/optimizer baseline | Binary64 regrouping, checked-i8 overflow and snapshot overlap must not silently change meaning. An order-relaxed API is a new semantic choice, not a faster implementation of the same strict fold. |
| Compare one array/access representation | B2/B5/B7, current container/API consumer before publication | Snapshot loops versus consuming/disjoint APIs versus a checked reuse/copy plan. Literal arrays, duplicate destinations, ragged/empty shapes, allocation/retention and end-to-end cost. B2 deep review chooses a feasible CPU probe without waiting for GPUs. |
| Defer parallel/placement adoption; make costs visible | B5/B7/B8/B10, real parallel consumer and admitted execution contract | Sequential/chunk/task/checked-plan alternatives, exact errors/cancellation and may-parallel versus required concurrency. Charge setup, transfer, synchronization and communication; local simulation is not network scaling. |
| Prefer checked library/interop experiment over ecosystem cloning | B7, concrete numeric library and supported foreign contract | Copied contiguous adapter versus strided view/generated validation; wrong rank/stride/context, lifetime escape and pending completion reject. No raw-pointer safety claim or unapproved FFI/dependency. |
| Reuse optimizer ablation at qualification | B10/M3-007, actual overlapping passes | Disable candidate pass while keeping equal semantics; compare independent results, compile/code/memory/runtime costs. Remove only on ANVL evidence of redundant benefit, not a foreign anecdote. |

Exact inputs, toolchains, targets and numerical budgets for these larger comparisons
remain to be frozen at their named gates. No new runtime/backend is selected.

2026-09-29 fifth screening: [representation/contract dossier](../experiments/process-018/representation-contract-screening.md)
adds COBOL/Forth/Eiffel, completing the frozen catalogue census but not C1's full
screening. Its seven worked distinctions are unexecuted counterexamples, not
compiler conformance tests. Reuse the following existing consumer comparisons:

| Priority / disposition | Owner and prerequisite | Acceptance and approval / reopen boundary |
| --- | --- | --- |
| Prefer numeric library/validated adapter | B2/B7/B9, amount/record or migration consumer before API publication | Explicit positive/negative ties, carry-overflow, malformed bytes and version pairs; preserve the same output/failure contract before comparing cost. New numeric semantics, dependency or ABI needs approval. Reopen on a consumer or mismatch. |
| Reuse behavioral API/substitution tests | B4/B6/B8/B9, provider/interface/view consumer | Ordinary composition versus constrained interface versus checked behavioral view; preserve valid clients, reject narrowed promises and stale views. Monitor configuration separately from validation/proof. Reopen on provider/version or usability evidence, not a new class preference. |
| Reuse recovery and staged-authority tests | B3/B5/B6/B8, callable/cleanup or generation consumer | Literal post-failure state/effect/cleanup and denied build access; bounded retries/expansion. Reject stack/comment-only safety evidence. No exceptions, unchecked stack model or new DSL approved. |

Do not require a foreign installation merely to test a current Rust/ANVL contract.
B2/B4/B6 deep reviews must choose meaningful feasible probes and preregister their
actual inputs/budgets; a host truth table or unrelated green suite is not closure.

2026-09-29 sixth screening: [systems-language dossier](../experiments/process-018/systems-screening.md)
deepens C/C++/Zig without expanding the census. Four C++ cleanup cases passed at
O0/O2; missing-cleanup/fatal-path/compile-limit observations and launcher failures
are retained. Native C/GCC evidence remains historical and Zig remains unexecuted.

| Priority / disposition | Owner and prerequisite | Acceptance and approval / reopen boundary |
| --- | --- | --- |
| Reuse checked target-bound adapters | B2/B7/B10, actual foreign/numeric API before publication | Explicit codec versus scoped view versus checked generated adapter: exact bytes, invalid layout/lifetime and destination-after-overflow. Reuse native P03/P04; a foreign checked primitive does not define ANVL's failure commit. New ABI/unsafe/dependency needs approval. |
| Compare acquisition-bound cleanup | B3/B5/B6, callable/resource API consumer | Manual Result/cleanup versus scoped owners versus checked cleanup plan; partial construction, transfer, repeated effects and fatal/release-failure traces. C++ witnesses do not select ANVL exceptions/destructors or cancellation. Reopen on a consumer or missed resource trace. |
| Retain bounded constants and explicit build authority | B6/B9/B10, measured repeated compile-time workload | Direct evaluation versus reusable interpretation versus bounded specialization; independent target results, depth/operations/value/output limits and denied host access. Reuse constant-engine research; no host build program inherits compile-time safety from a branch quota. |
| Compare useful generic reuse within a cost budget | B4/B8/B10, two-type/two-axis API extension | Ordinary calls/library versus specialization/shared checked implementation. Expected resolution, diagnostics, code size and compile cost; no logical-equivalence assumption from a constraint label. No broad generic/overload policy adopted. |

Freeze real consumer inputs and numeric budgets before these larger trials. Keep
direct LLVM and accepted cleanup/effect/numeric rules; foreign documentation and
the finite C++ witness are evidence inputs, not reapproval of the architecture.

2026-09-29 seventh screening: [managed/task-lifecycle dossier](../experiments/process-018/managed-screening.md)
deepens Go/Java/C#/Kotlin/Swift. Seven worked cases are source deductions,
not executions. These refine existing comparisons without adding another runtime
portfolio or changing ANVL support.

| Priority / disposition | Existing owner and gate | Required distinguishing observation |
| --- | --- | --- |
| Retain boundary validation; compare concise APIs | B2/B7/B8, real record/foreign API before publication | Explicit variants/decoder versus flow notation/generated checked adapter; identical missing/null/malformed acceptance, then total repair cost. |
| Compare failure context within accepted completion rules | B5/B6, cleanup/failure API freeze | Current Result/cleanup versus acquisition scope versus bounded completion record. Exact primary/secondary errors and release attempts; select feasible installed-host replay during B6 review. |
| Strengthen task/isolation comparison; defer new scheduler | B3/B4/B5/B6, existing concurrency consumer before shared ABI | Accepted-work, acquisition/delivery, re-entry and unresponsive-child histories; source isolation is not whole-operation atomicity or a deadline. Reopen for real consumer/failure evidence. |
| Compare complete deployment contracts | B4/B7/B9/B10, native/module/embedder consumer | Capability-preserving baseline versus AOT/specialized/shared implementation; charge runtime/dependency closure and generic code growth. Unsupported dynamic features do not earn speed credit. |

Full alternatives, prerequisites, approval boundaries and reopen triggers live in
the shared dossier and existing concurrency plan. Current cleanup/data probes can
precede source concurrency; actual scheduler/target claims cannot be replaced by
host truth tables. New source/runtime/dependency contracts still need approval.

2026-09-29 eighth screening: [concise-API dossier](../experiments/process-018/dynamic-api-screening.md)
deepens Python/JavaScript/TypeScript/Ruby/PHP/Perl. Its six handoff rows own the
alternatives, falsifiers, prerequisites, acceptance and approval/reopen gates;
they refine existing rows above rather than create another feature portfolio.

- B2/B7/B8: retain decoder acceptance; compare flow/generated conveniences under
  fixed flags and false-like/missing/malformed fixtures. Labels do not prove data.
- B3/B5/B6/B8: compare explicit factories/options/scopes with convenient calls;
  include repeated/escaped calls, exact effects and cleanup outcome precedence.
- B4/B8/B9: compare delegation and scoped/conflict-resolved extensions with an
  earlier-defined wrapper and independent clients; lookup context is part of the API.
- B2/B3/B7/B10: compare explicit consumption/length/byte profiles with compact
  packing; B2/B4/B6 also distinguish copy protocols using the actual Node witness.

Four JavaScript observations passed and an unchanged oracle rejected descriptor
copying as a substitute for value copying. Other languages' cases remain sourced
expectations. No feature adoption, runtime portfolio or performance ranking.

2026-09-29 ninth screening: [evaluation/abstraction dossier](../experiments/process-018/evaluation-abstraction-screening.md)
deepens Haskell/Scala/Julia/APL/Koka/Idris 2. Nine worked discriminators and five
shared handoff routes cover demand/retention, interface laws, identity/selection,
shape/context, fusion, resumption and proof trust. None was executed this pass.

The B2/B3 library baseline, B4 two-provider abstraction, B5/B6 ownership/control,
B8 inspectable context, B9 evolution and B10 assurance/optimization questions
inherit the dossier's alternatives, prerequisites, independent acceptance cases,
approval boundaries and reopen triggers. Its suggested machine-readable views
are hypotheses to compare under equal budgets, not new syntax or an AI benefit
claim. Sources and whole-language/runtime qualifications remain distinct.

2026-09-29 tenth screening: [actor/host dossier](../experiments/process-018/actor-host-screening.md)
deepens Erlang/Elixir/Pony/Roc with six worked histories, source/version limits
and four existing-batch handoffs. B5/B6 distinguish accepted, committed and
replied operations, restart dependencies and external cleanup; B5/B10 separates
safe access from control progress and retention; B7/B9 separates identity,
compatibility, permission and host trust. Current service/receipt tests are
feasible B6/B7/B8 review inputs, not new runtime evidence. Proposed protocol/
requirement views compete with ordinary tagged state and explicit adapters;
they remain unexecuted hypotheses, not an AI benefit or feature adoption.

The 2026-09-29 [live-tooling screening](../experiments/process-018/live-tooling-screening.md)
integrates Racket/Pharo-Smalltalk/Hazel/Unison with six worked interactions and
five existing-batch handoffs. Three current service tests passed: incomplete
analysis/build separation, reconstructible checked candidates with remaining-hole
rejection, and nonempty valid deterministic replay. Shared compiler paths are not
independent semantic proof; neither those tests nor upstream research establishes
agent productivity. Realistic retrieval, ordinary generated code and rebuild/
restart remain serious baselines. No executable partial programs or live runtime
authority is approved by this screening.

The final C1 [assurance pass](../experiments/process-018/assurance-screening.md)
completes the 50-record breadth census. Five worked interactions and seven
statement reviews distinguish adequate requirements, checked premises, actual
events, translation identity and verification outcomes. B10 compares the existing
test baseline with a narrow checker and a requirement-bound evidence challenger;
new numeric proof scope remains gated. Current model/corpus replays passed, not
a full proof of implementation correspondence. The subsequent C2 map is complete;
that checkpoint preceded the ten completed reviews and current handoff above.

## Demand evidence, separate from feature availability

Sources accessed 2026-09-06. These surveys sample different communities, dates
and questions. Do not combine their percentages or treat popularity as proof of
correctness, safety or ANVL adoption. Proposal votes, rejected alternatives and
real-world issue reproductions must supplement surveys before design promotion.

| Signal | What the source supports | Route into the inventory / next check |
| --- | --- | --- |
| D01: [Rust 2025 survey](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results/) | Generic constant expressions and improved trait methods are prominent requests; compilation/storage costs and complexity remain concerns. | F12/F15/F17/F28/F32: compare useful expressiveness against build cost and comprehension. Review detailed proposals before adopting a mechanism. |
| D02: [Python typing 2025 survey](https://engineering.fb.com/2025/12/22/developer-tools/python-typing-survey-2025-code-quality-flexibility-typing-adoption/) | Respondents request structural/type-level capabilities, ADTs, runtime guarantees, concise syntax and consistent tools; library coverage is a pain point. | F03/F09/F12/F16/F17/F29/F32: port typed-data and wrapper tasks; measure verbosity and errors. The sample is especially interested in typing, not all Python users. |
| D03: [Go 2025 survey](https://go.dev/blog/survey2025) | Command help/discoverability remains an improvement opportunity. | F31/F32: clean-environment build/run/dependency tasks; count failed attempts and documentation lookups, not just syntax length. |
| D04: [State of JavaScript 2025 usage](https://2025.stateofjs.com/en-US/usage/) | Respondents identify static typing, development experience and optimization as benefits of a build step. | F16/F32/F33: preserve these benefits while measuring setup and build overhead. This is evidence of perceived benefits, not a vote for ANVL's architecture. |

No comparable demand study has been completed here for the other languages. Mark
that evidence missing rather than inferring demand from language documentation.
For each selected batch, add dated issue/RFC links, rejected designs and concrete
failure cases alongside its survey evidence; an unsupported demand assertion is
not a reason to implement a feature.

### Industry language-selection requirements — 2026-09-25

The owner's clarification is about **what ANVL should offer programmers**, not
only how we conduct migrations. The cases below are concrete selection signals,
not representative demand surveys. Publication dates, context and contrary cases
are in the [source dossier](../experiments/process-018/migration-lessons.md).
The requirement column is our translation of those needs into ANVL product
targets; it is not an assertion that each team requested that exact design.

Carry these outcomes into the existing F-ID batches. They are requirements to
evaluate and satisfy for the named use cases, not merely a list of interesting
keywords. Selection of new syntax, type rules, memory mechanisms or public ABI
still needs the existing evidence and owner gate. No new capability IDs are needed.

| Selection signal / primary source | What ANVL should offer; implementation home | Current gap, not a parity claim | Evidence before claiming the requirement is met |
| --- | --- | --- | --- |
| [Bun](https://bun.com/blog/bun-in-rust): earlier detection of lifetime mistakes and less manual cleanup | Safe ownership/access plus ergonomic deterministic resource cleanup, including error paths; language/type system and library contracts, F19/F20/F23/F24 | Affine/access foundations exist; general user-facing cleanup and foreign-lifetime composition remain incomplete. | B5/B6: real source acquires multiple resources and transfers one through a callback; independently verify cleanup on success/failure/cancellation and reject illegal lifetime use. Compare explicit scopes with automatic cleanup, including annotation cost. |
| [Turborepo](https://vercel.com/blog/turborepo-migration-go-rust) and [Dropbox](https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine): enforce important constraints through types | Expressive data/state modeling and reusable APIs that make invalid operations difficult or statically rejected; F03/F10/F12/F15/F24, with P08 as a candidate | Bounded records/variants and type foundations are not complete abstraction, trait or protocol support. | B4/B5: two implementations behind one API, a stateful resource and invalid clients; compare ordinary state checks and typed constraints for prevention, diagnostics, compile cost and complexity. |
| [TypeScript's Go rationale](https://github.com/microsoft/typescript-go/discussions/411): ergonomic mutable, bidirectional, polymorphic graphs without pervasive memory bookkeeping | Practical trees, shared/cyclic graphs and heterogeneous nodes, with memory/layout control where needed; F04/F12/F13/F19/F21 | Memory-family models exist; broad source-level graph management, reclamation and runtime polymorphism are not delivered. | B4/B5: port a small bidirectional AST/name-resolution workload. Compare suitable owned/arena/managed candidates on the same behavior, including cycles, mutation and reclamation; measure source/repair burden as well as memory and speed. Do not force a data-model redesign merely to make one candidate look good. |
| [Copilot](https://github.blog/ai-and-ml/generative-ai/migrating-the-github-copilot-runtime-to-rust-using-copilot/): low startup and steady-state overhead | Native executables and libraries without an unrelated mandatory VM/UI/process; pay-for-use runtime services and efficient abstractions, F15/F22/F33 | Bounded portable execution and native experiments exist; production-native applications/libraries and their costs are not qualified. | B10/M3: real native app and library, cold start, idle/loaded memory, throughput, artifact size and compile cost; compare an equivalent hand-written baseline. AOT or generics alone do not establish low overhead. |
| Copilot and [Turborepo's integration experience](https://vercel.com/blog/how-turborepo-is-porting-from-go-to-rust): usable mixed-language integration | Callable libraries with a deliberate foreign ABI and practical C-library wrappers; optional contained process/component paths, F18/F22/F30/F33 | Private bridges are not a stable public FFI, supported SDK or general embedding facility. | B7: call into and out of a real library from contrasting consumer runtimes, including allocation ownership, errors and callbacks. Measure boundary overhead and package/build burden; retain native guest containment. |
| [TypeScript native tooling](https://devblogs.microsoft.com/typescript/typescript-native-port/) and [Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/): useful parallel work and efficient sharing. The March 2025 port post itself does not discuss parallelism; the shared-memory multithreaded parsing/checking/emitting is documented in the [TypeScript 7.0 announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/) (2026-07-08; source added 2026-10-12) | Safe shared-state/transfer mechanisms, bounded scheduling, cancellation and backpressure through coherent language/runtime/library APIs; F19/F21/F25/F26 | Source async/tasks and general shared objects are deferred; compiler-service cancellation is not their implementation. | B5: common cache/queue/aggregation workloads versus sequential control; test histories, contention, cancellation and retention. More threads are not the acceptance criterion; useful scaling within the same contract is. |
| [Discord](https://discord.com/blog/why-discord-is-switching-from-go-to-rust): predictable latency under a long-lived workload | Memory/resource choices that serve both throughput-oriented and latency-sensitive profiles; F19/F21/F33 | Abstract memory comparisons and slice allocation evidence do not demonstrate service tail latency. | B5/B10: long-lived and batch workloads, p99 latency, peak/quiescent memory and reclamation work under equal limits. Historical Go results do not select ANVL's collector policy; no mandatory universal GC or collector-free promise. |
| Turborepo: correct platform operations and existing native-library reuse | Honest cross-platform file/process APIs with explicit target-specific capabilities, plus usable text/collections/networking and native adapters; F05/F22/F24/F30/F33 | Restricted byte/host facilities are not a general standard library or qualified OS abstraction. | B2/B7: actual declared-host tests for permissions, paths, process lifecycle and unsupported operations. No silent success for a requested guarantee the platform cannot provide; errors/availability rules require the appropriate contract approval. |
| Turborepo and Copilot: sharing implementation across products, with manageable dependencies | Reusable modules/packages and independently consumable libraries; reproducible builds, auditable native/transitive closure and versioned APIs, F18/F22/F31 | Repository locking/provenance and modules are foundations, not a mature package ecosystem or package manager. | B9: two consumers reuse one package without duplicated logic; clean/offline build and upgrade/rollback. Evaluate maintained-library availability and wrapper cost; small dependency count alone is not safety, and documentation cannot manufacture an ecosystem. |
| TypeScript native tooling and Turborepo's early Go choice: short feedback loops and approachable development | Fast build/check/edit/debug workflows, actionable human/AI diagnostics, maintainable source and APIs; F07/F12/F15/F32/F34 | Formatter/diagnostic/service evidence exists; broad everyday usability and human/AI productivity advantages are unproven. | B8: realistic cold and repeated edit tasks with fixed resources, total time to a correct result, diagnosis/repair effort and independent user evidence. Report implementation complexity and cognitive cost; terse syntax or a fast compiler alone is insufficient. |

The additions sharpen existing plans rather than assert ten new implemented
features. In particular, **general resource cleanup, ergonomic graph management,
public library/FFI delivery, real source concurrency, platform libraries and the
complete build/debug/package experience still need executable proof**.

Resolve the important tensions with matched programs: safe lifetime control versus
easy graph mutation; static prevention versus API/type complexity; native reuse
versus build/supply-chain cost; shared-state throughput versus predictability;
specialization versus build time and binary size. Compare mechanisms at the named
B4/B5/B7/B8/B9/B10 checkpoints, reusing B2's practical-library workloads. The goal
is to provide the useful capability, not require Rust spelling, Go's collector,
or every competing mechanism in one mandatory runtime. Preserve simpler defaults
and make additional costs explicit; any proposed profile must prove safe composition.

When a batch activates, its task owner must reference the applicable requirement,
name its real ANVL consumer, and record implemented/partial/unsupported plus the
source-level acceptance evidence and remaining gap. A host-Rust prototype, paper
design or successful migration workflow cannot close the programmer capability.
Apply this alongside the existing application-first schedule, not as a reason to
delay the accepted CLI work or claim a new priority/semantic approval.

## Prospective-feature register

The [language matrix and deeper reviews](language-matrix/README.md) supply the
expanded per-language evidence view, including ANVL's desired/current/remaining
columns. Existing F/P IDs and the B comparisons below remain the shared owners;
multiple comparable mechanisms do not create multiple implementation tasks.

P-IDs identify experiments, not new semantic primitives. All entries below are
**proposed/unvalidated as complete capabilities**, even where components already
exist. Shared F-IDs and existing records are the implementation homes. None claims
world-first novelty, unrestricted program equivalence, or an AI-only possibility.

Existing research homes:

- **AI:** [frozen AI-native positioning](ai-native-positioning-2025-2026.json) and
  [AI-native product contract](../experiments/process-018/ai-native-contract.md).
  The contract maps stakeholder hypotheses, lifecycle benefits and adaptation to
  these existing F/P/B owners; it adds no feature IDs or measured advantage.
- **HC:** [historical concepts](historical-concepts-2026.json).
- **RI:** [recovered ideas portfolio](recovered-ideas-portfolio-2026.json).
- **Delivery:** [current bounded closure evidence](../experiments/delivery-closure-001/closure-audit.md).

Prior-art anchors for this pass:
[Hazel/ChatLSP](https://arxiv.org/abs/2409.00921) studies typed-hole context for LLM
generation; [Unison](https://www.unison-lang.org/docs/the-big-idea/) demonstrates
design opportunities from content-addressed code. These support investigating
mechanisms, not attributing their inventions to ANVL or claiming measured ANVL wins.
Original citations for historical mechanisms remain in HC and RI.

The focused comparison above extends P01-P09's comparator choices without changing
their status or allocating duplicate proposals. Live-environment work remains under
RI-LIVE-ENVIRONMENT. No additional demand survey or implementation experiment was
completed for these 13 additions; their inclusion is based on design relevance.
(2026-10-12: the focused table now has 29 rows; the 16 rows dated 2026-09-29
state their own evidence, and none adds a demand survey.)

| Candidate / user benefit | Reuse and prior art | Smallest falsifiable experiment and baseline | Main risk / disposition trigger |
| --- | --- | --- | --- |
| P01: compiler-guided completion of unfinished functions | F07/F24/F32/F34; existing typed holes, semantic slices and AI tooling. Hazel/ChatLSP is direct prior art. | Same frozen tasks: text-only context vs typed/effect-aware context. Score accepted behavior, invalid candidates, repair time and exact tokens when available. | Context can be stale/incomplete; effects are not runtime grants. Trial when holes and context have source-level witnesses; retain only demonstrated gains. |
| P02: checked transactional edits with evidence | F24/F32/F34; existing service transactions and Delivery; AI semantic repair; HC-LCF-KERNEL. | Extend existing stale/overlapping edit fixtures; compare ordinary patch plus recheck against structured preconditions and receipts. | A receipt is not proof of all behavior; external effects may not roll back. Extend existing machinery, never create a second edit engine. |
| P03: semantic change explanations | F18/F24/F32/F34; semantic graph, effect summaries; HC-ASSUMPTION-MAINTENANCE. | API/effect change with known impacted callers and planted false positives; compare text diff plus search with a bounded semantic report. | Missing dynamic/foreign edges; label incomplete analysis. Add only if reviewers find consequential changes more accurately at acceptable cost. |
| P04: contract-directed performance search | F19/F24/F28/F33; existing interpreters/SSA/backend evidence; RI-CERTIFIED-LOWERING, HC-PARTIAL-EVALUATION. | Two implementations of one pure kernel: validate selected properties/differential cases, then compare speed, memory, size and search cost under fixed budgets. | Tests are not general equivalence proofs; noisy benchmarks/overfitting. Start only with adequate validation and a real bottleneck; deterministic acceptance, optional AI proposal generation. |
| P05: checked API/schema migration assistance | F16/F18/F22/F31/F34; AI mixed-language migration, HC-SOFTWARE-REJUVENATION and HC-SAGAS. | One API version change and callers; compare standard codemod plus tests with semantic migration. Preserve unsupported cases as explicit obligations. | Language/runtime mismatches, data loss and non-atomic external changes. Begin with local source-only migration; no automatic deployment authority. |
| P06: bounded recovery of derived tooling state | F27/F32/F34; HC-SELF-STABILIZATION and Delivery recovery evidence. | Reuse corruption/stale-state fixtures; compare explicit clean rebuild against incremental recovery for convergence, retained authority and recovery work. | Hidden authoritative state or repeated faults invalidate assumptions. Expand only with a fault model and recovery bound; not autonomous rewriting of source or grants. |
| P07: one schema with checked boundary adapters | F03/F16/F22/F29/F30; existing typed representation and serialization boundaries; derivation/validation approaches in comparator languages. | Versioned data schema with valid/malformed input; compare handwritten adapters with generated adapters for round-trips, size, diagnostics and drift. | Encoding/version semantics differ; static types cannot validate untrusted bytes alone. Investigate before adding broad reflection or another schema language. |
| P08: protocol-aware APIs that prevent invalid sequences | F12/F19/F25-F27; RI-TYPESTATE and RI-SESSION-PROTOCOLS. | Reuse bounded transaction model; compare runtime enum validation, typestate and session-style APIs under cancellation/retry/version skew. | State/type explosion and hostile remote peers. Preserve runtime boundary checks; promote only if prevention gains justify API/checker cost. |
| P09: compact source and task-specific semantic views | F09/F15/F32/F34; existing source-density and agent-usability experiments; AI bidirectional projections, HC-VIEW-UPDATE. | Equivalent source forms and bounded semantic slices on identical edit tasks; measure tokens, review accuracy and round-trip identity. | Ambiguity, hidden meaning, incompatible views. Reuse prior density results; source remains authoritative unless separately approved. |

### Quality-tooling follow-through — 2026-09-28

F24/F32/F34 and B8/P02 also own the future configurable lint/CI quality profiles
and metric-assisted change review in the
[quality-metrics research/pilot](../experiments/process-018/quality-metrics.md).
Reuse the existing diagnostic/service/change paths where applicable; no new P-ID,
parallel edit engine, implemented command or language-validity rule is introduced.
Compare existing lint/test-map review with metric-assisted review first. A later
bounded domain-directed mutation/AI trial needs independent expected answers and
held-out faults, actual cost and rejected-suggestion reporting; killing the mutants
used to generate tests is not evidence of general fault detection. Numeric gates
and productivity claims await the dossier's calibration/promotion checkpoint.

## Reuse and duplicate-prevention rule

Before opening a feature task or writing an implementation:

1. Map the request to F-IDs. Search this document, the inventory, AI/HC/RI records,
   accepted decisions, tasks, experiments and production code. Record the matches.
2. Name the existing implementation/experiment home and the missing behavior.
   Reuse it; do not create separate implementations for language-specific aliases.
3. Compare mechanisms within that capability batch. Traits, interfaces, protocols
   and typeclasses share F12 research, but their dispatch/coherence/type semantics
   must be compared rather than declared identical. Cleanup constructs share F20;
   comprehensions/iterators/generators share F02/F07/F08 evaluation.
4. Resolve placement: existing primitive, library, runtime profile, tooling, FFI,
   or genuinely new source semantics. A shared test corpus can compare alternatives
   without merging their implementations prematurely.
5. Reopen a completed experiment only with a recorded trigger: changed constraints,
   new evidence, a concrete unsupported task, measured regression or expired
   version assumptions. Link the earlier result and explain what changes.
6. Update the existing task/evidence first, then this register and the inventory.
   If a new capability truly falls outside F01-F34, allocate its next ID in the
   inventory once and link it here. Do not renumber existing IDs.

Each started batch records F/P IDs, demand source or explicitly hypothetical need,
prior-art links and the existing implementation/experiment home. Apply the design
pressure-test and feature-quality checkpoints in [CONTRIBUTING](../CONTRIBUTING.md)
for comparisons, oracles, contract/pin freeze, TDD, measurements and disposition.
Use the current task/evidence formats; no new database or duplicate checklist is
needed. Unsupported cells cannot become wins for doing less work.

## Execution order and promotion

The [application plan](../experiments/log-cli-001/plan.md) owns current scheduling.
The ordering below describes dependencies, not a demand to finish every prospective
comparison before building the frozen CLI workloads.

1. **Usability floor:** close accepted source-to-execution gaps identified in the
   inventory. Do not let speculative features displace basic executable programs.
2. **Architecture-sensitive comparisons:** callables, abstraction, cleanup and FFI
   before locking interfaces that constrain them. Use the tables to select credible
   comparator mechanisms, not to implement all of them.
3. **Bounded differentiation:** P01-P03/P09 can reuse existing tooling research;
   P06 extends recovery evidence only for a new fault model. P04 needs adequate
   optimizer validation; P05/P07 need actual versioned boundaries; P08 needs a
   concrete stateful protocol. These are prerequisites, not milestone approvals.
4. **Promotion:** only after a real task, negative tests and comparative evidence,
   choose implement/reuse/library/interop/defer/decline. New semantics or authority
   require the existing owner/decision process. Run correctness, security,
   resource, reproducibility and usability checks; publish limits with the result.

This update is documentation research, not execution of the prospective trials.
Demand sampling is initial, and full per-feature/per-version comparative programs
remain future batch work. Review this document whenever its capability status,
evidence, versions or candidate disposition changes; refresh the handbook snapshot
after review, not merely to silence a stale check.

## B6 finite review follow-through — 2026-09-29

[The owning review](../experiments/process-018/failure-effects-review.md#b6-synthesis-and-prioritized-development-handoff)
completes finite research/handoff for F20/F23/F24/F28/F29 and recovery interactions.
Three cleanup forms satisfy 27 fixed histories; two injected faults and two Java
exception-object boundaries expose omitted cleanup and lost error information.
Eight current ANVL checker/IR tests pass within their stated limits.

Keep the approved Result/closed-effect/finite-constant baseline. Compare a bounded
completion record at the next real resource API; richer handlers require a
callback/task/search consumer and zero/one/repeated/abandoned-resumption evidence.
Library/typed generated adapters precede executable macros or runtime reflection
unless the same schema consumer needs more. The current finite-query comparison
is assigned to B8 before its review closure. The owning eight-row handoff supplies
dependencies, acceptance, approval and reopen triggers without a second queue.
No support labels, semantic authority or universal performance ranking change.

## B5 versioned-cache checkpoint — 2026-09-29

[The owning partial review](../experiments/process-018/memory-concurrency-review.md)
compares locked state, immutable snapshots, a bounded-message owner and checked
optimistic phases with a sequential control. The independent completed-history
checker catches stale/torn/lost-update traces; actual scheduling coverage is bounded.
A cold 48-byte retention failure is preserved and investigated. Initialized-caller
measurements account for that lifetime separately; they do not prove zero host
footprint or choose a language-wide runtime.

Reuse the simple lock baseline for this prototype workload. Keep snapshots/owners
for their distinct sharing/isolation benefits; extra optimistic validation has not
earned a general recommendation. F19-F21/F25-F27 and P08 retain the existing B5/M6
formal/authority gates. That cache-only checkpoint left B5 open. The subsequent
completed review adds native queue/cancel/commit, lock/poison, cycle/phase-owner
and runtime-state/typed-handle witnesses, with literal faults and source-boundary
replays. Eight prioritized handoffs preserve production gates; C3 is now 5/10.
The chosen lesson is explicit lifetime and completion responsibility, not a
mandatory collector, actor runtime or new language-wide type mechanism.

## 2026-10-12 check

Scope: claims about other languages and the 2025-2026 landscape were checked
against primary pages read on 2026-10-12. ANVL rows were checked against the code
at a7f55af (feat/enums, unmerged; the research was written at cc2e1dfe). Source,
tests and commit messages were read; nothing was built or run.

Corrected, with history kept in place:

- C++ row (F28-F29): "do not count draft-only reflection as deployed parity" now
  says reflection is in the technically complete C++26 ([WG21 trip report](https://herbsutter.com/2026/03/))
  and in GCC 16.1 behind `-freflection` ([GCC 16 changes](https://gcc.gnu.org/gcc-16/changes.html)),
  still scoped to that standard, compiler and flag.
- Zig 0.15.2 row: the pinned scope is kept. A note adds 0.16.0's `std.Io` futures
  and the current 0.17.0 (2026-10-01, [downloads](https://ziglang.org/download/)).
- Checkpoint 015 Clojure sentence: the pinned 1.12.4 scope is kept; current stable
  1.12.6 and 1.13.0-alpha9 are noted ([downloads](https://clojure.org/releases/downloads)).
- Industry row "TypeScript native tooling and Pingora": the March 2025 port post
  does not discuss parallelism, so the [TypeScript 7.0 announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/)
  was added as the source for shared-memory parallel work.
- Prospective register: "these 13 additions" is kept, with a note that the
  focused table now has 29 rows.
- Spacing typos such as "has50", "contain72", "Decision0037" and "cold48-byte".

ANVL statements:

- Both "ANVL now" rows now give the cc2e1dfe text and the a7f55af state. Newly
  executing at a7f55af: `loop`/`break`/`continue`/early `return`, signed integers,
  chars, Copy tuples, Copy enums and `Option`/`Result` with `?`, literal/char/
  tuple/variant patterns and text byte/scalar queries. Still rejected by source
  elaboration: generic and contract-bearing functions (`generic_or_contract`),
  generic records, match guards, public record/enum interfaces, `const`
  declarations and type aliases (`module_shape`), `take` parameters and float
  literals (crates/anvl-elaborate/src/lib.rs). These agree with the inventory's
  2026-10-12 status update.
- "Still rejects contract-bearing functions" and "the public-export boundary
  still rejects" are marked as still true at a7f55af.

Rechecked, no change needed: survey sources D01-D04 (titles, dates and the cited
findings); the Bun (2026-07-08), Turborepo (2023), Dropbox (2020), TypeScript-Go
#411 (2025-03-05), Copilot runtime (2026-09-16), TypeScript port (2025-03-11),
Pingora (2022) and Discord (2020) posts; Hazel/ChatLSP (arXiv 2409.00921,
DOI 10.1145/3689728); Unison's big-idea page; and the Elixir (v1.20.4) and Erlang
(OTP 29.1.1) reference links.

Not verified, left unchanged: whether LOG-003's "current default-budget failure"
(development-order table) and B2's failed default-budget comparison still hold.
At a7f55af the CLI runs without flags under finite defaults (9efbb471), but that
comparison was not rerun. The Swift book link was not re-fetched. All 251
relative links, including anchors, resolve in this snapshot.
