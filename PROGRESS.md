# ANVL progress

Generated view — edit the owning records, not this file. After reviewing changes,
run `pwsh -NoProfile -File tools/design-check.ps1 -RecordReview` to cascade the
updates into this dashboard and the documentation snapshot. Normal checks are
read-only and reject a stale view; there is no background watcher.

This reports recorded status, not newly executed tests. Task completion is bounded
by its acceptance contract; it is not full-language, native-backend or release
completion. Quality status is reported separately and is not requalified here.
Counts are bookkeeping, not a percentage of a finished language.

Research-to-delivery connections and current-input gaps are in the
[generated trace report](experiments/process-018/traceability.json), with
[owning routes and evidence watchpoints](research/feature-design-evidence-audit-2026.md#executable-trace-routes).
Its code scopes are not function-level test coverage; stale observations stay
unqualified until their owning checks are reconciled.

## At a glance

[Product goals](#product-goals) · [Original roadmap](#original-roadmap) · [AI-native delivery](#ai-native-delivery) · [Current execution](#current-application-execution) · [Task details](#task-details)
· [Features](#language-features) · [Native roadmap](#native-compiler-roadmap)
· [Programs](#proof-program-portfolio) · [FORGE and Performance Lab](#ecosystem-path)

| Task family | Complete | In progress | Blocked | Planned | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| CONF | 1 | 0 | 0 | 0 | 1 |
| DELIVERY | 5 | 0 | 0 | 0 | 5 |
| DIAG | 1 | 0 | 0 | 0 | 1 |
| LOG | 1 | 3 | 0 | 1 | 5 |
| M0 | 7 | 0 | 0 | 0 | 7 |
| M1 | 1 | 0 | 0 | 0 | 1 |
| M1A | 6 | 0 | 0 | 0 | 6 |
| M1B | 11 | 0 | 0 | 0 | 11 |
| M1C | 3 | 0 | 0 | 0 | 3 |
| M1D | 2 | 0 | 0 | 0 | 2 |
| M1E | 4 | 0 | 0 | 0 | 4 |
| M1F | 7 | 0 | 0 | 0 | 7 |
| M2 | 7 | 0 | 0 | 0 | 7 |
| M3 | 1 | 1 | 0 | 0 | 2 |
| NAME | 1 | 0 | 0 | 0 | 1 |
| PROCESS | 14 | 4 | 0 | 0 | 18 |
| RELEASE | 0 | 1 | 0 | 0 | 1 |
| SRC | 1 | 0 | 0 | 0 | 1 |
| UPGRADE | 2 | 0 | 0 | 0 | 2 |

85 task cards. Milestone gate completion is not completion of every subsequent implementation slice.

## Product goals

**First, preserve correct programs and the limits on what they can do.** A
faster change that misses a caller, weakens a contract or widens authority
fails. Check an expected answer independently, including a case that should
fail. Keep one readable source. Try optional agent views and external proof
tools on the same task before adding complexity to ordinary edits.

Compare the current workflow with one change at a time. Hold inputs, budgets
and acceptance tests fixed. Use the [product contract](experiments/process-018/ai-native-contract.md)
and [guide §0.10](anvl_unified_development_guide_v0_4.md) for the full measures.
The evidence below is scoped to the linked workloads.

| Goal | What counts as improvement | Evidence and next comparison |
| --- | --- | --- |
| Faster verified changes | Less time from assignment through independent acceptance, including setup, retries and review. Report completion, failures and safe abstentions alongside median and tail time. | **Inconclusive.** The [original trial](experiments/agent-usability-001/results.json) recorded 63 and 65 secure successes per 100. Repeat matched edits with identical checker inputs and hidden caller tests. |
| Fewer escaped defects | Fewer defects found after acceptance per accepted change, by severity, over the same follow-up window. Count planted faults caught before acceptance separately. | **Prevention demonstrated on examples.** The [stats tests](crates/anvl-elaborate/tests/programs.rs) now catch two out-of-range values and a bad merge. Establish a follow-up baseline before claiming fewer escapes. |
| Catch faults earlier | Compare fixed cases with each added check on the same planted faults. Record which check catches each fault first, misses, diagnosis time and extra runtime. | Use the [testing walkthrough](examples/testing/README.md) for unit, integration, end-to-end, seeded property-based and bounded model-based tests. The CLI finds 8 for the faulty byte mask and `FW` for the bank fault. Compare diagnosis cost next. Keep finite byte enumeration separate from [formal verification of seven model obligations](spec/decisions/0037-bounded-mechanized-assurance-bridge.md). |
| Fewer tokens per verified change | Divide total model input and output across all attempts, including failures and retries, by verified changes. Report missing usage and zero completions as unavailable. | **Open.** Compare source search with [`anvl impact`](README.md#see-which-callers-might-change) on the same edits. Include tool context and actual model usage. Pair with review time under [0052](spec/decisions/0052-build-modes-and-cache-correctness.md). |
| Less human review effort | Less independent human review and rework time at equal or better accuracy. Count missed impacts and false alarms on blinded examples. | **Open.** The [pilot](experiments/agent-workflow-closure-001/README.md) explains the original 0/20 agent impact score and grading limits. Measure humans on changed, unchanged and invalid edits. |
| Competitive builds and execution | [Targets](examples/basics/PERFORMANCE-GOALS.md) include a 300 ms one-function rebuild, 1 s edit to run and release time ≤1.10× checked Rust on geometric mean, ≤1.5× on the worst kernel. Keep memory and size visible. | **Partial.** [Compact Windows packages](examples/basics/bench/README.md#compact-packages-december-13-2026) were 95.7% smaller at the median and took 16.5% less time across the six kernels. The 809 kB median beats Go's size. Time remains 1.53× checked Rust overall and 2.60× on particles. Profile the remaining launch cost and reuse of unchanged work. Cranelift still needs full-size array support. |
| Deployment efficiency | Reach the first validated result with fewer shipped bytes, less time or less memory at equal behavior and isolation. Account for build and host costs separately. | **Partial.** The [Windows telemetry baseline](examples/basics/bench/README.md#deployment-efficiency) measures an 830,588-byte executable and a 9,970-byte offline page. Test the cost of the fixed Wasm memory page with admission and adapters intact. Steady memory and device results remain open. |
| Easier maintenance | A different maintainer completes a follow-up change correctly with less time, help and rework. Verify affected clients and one unchanged client. | **Open.** Use [LOG R03/R07](experiments/log-cli-001/plan.md) when two applications share a module. Change the parser once and rerun both clients against independent fixtures. |

**When goals conflict**, keep the simpler working default if evidence is
missing or a saving shifts work to reviewers. For example, a smaller prompt
that hides an affected caller loses. A slower clean build may be worth a
faster edit loop only if both stay within their budgets. Show both results.
For the [controlled agent study](spec/decisions/0035-causal-agent-benchmark.md)
use its preregistered success, cost and authority rules. Reopen a choice if
the advantage disappears on a new workload or a regression surfaces.

## Original roadmap

**32 of 33 first-backlog entries have completed cards.** Outstanding by exact ID — COMP0 (no task card).

<details>
<summary>First implementation backlog from guide §66</summary>

| ID | Task status | Original task |
| --- | --- | --- |
| [M0-000](tasks/M0-000.json) | complete | Import v0.3.1 authority graph and reject any guide/kit/schema/hash mismatch. |
| [M0-001](tasks/M0-001.json) | complete | Create monorepo, contribution policy, license, code owners, CI skeleton, and generated-artifact policy. |
| [M0-002](tasks/M0-002.json) | complete | Generate keyword, operator, constant, diagnostic, semantic-kind, rule, obligation, and schema bindings from the graph. |
| [M0-003](tasks/M0-003.json) | complete | Implement task, evidence, target, profile, experiment, authority, and slice-completeness schemas. |
| [M0-004](tasks/M0-004.json) | complete | Create rule-to-obligation coverage report and fail CI on orphan or stale normative assets. |
| [M0-005](tasks/M0-005.json) | complete | Create deterministic command runner and JSON result envelope. |
| [M0-006](tasks/M0-006.json) | complete | Establish independent-semantics track and mechanization skeleton before static semantics expand. |
| [M1A-001](tasks/M1A-001.json) | complete | Implement UTF-8 byte source model, line mapping, and invalid-byte diagnostic. |
| [M1A-002](tasks/M1A-002.json) | complete | Implement lossless lexer with nested comments, literal normalization, and trivia. |
| [M1A-003](tasks/M1A-003.json) | complete | Implement immutable full-fidelity green syntax nodes, navigable red wrappers, checked construction, session identity, and observable structural reuse. |
| [M1A-004](tasks/M1A-004.json) | complete | Implement precedence parser and bounded deterministic recovery from EBNF. |
| [M1A-005](tasks/M1A-005.json) | complete | Implement the canonical formatter, parse/format/parse and idempotence properties, and reuse-aware single-edit incremental reparse with clean-parse equivalence. |
| [M1B-001](tasks/M1B-001.json) | complete | Implement module graph, explicit imports, visibility, and symbol IDs. |
| [M1B-002A](tasks/M1B-002A.json) | complete | Compare shared obligation representations and semantic identity/evolution models; retain M1B-002's bounded bidirectional design as the conservative type-checking baseline. |
| [M1B-002](tasks/M1B-002.json) | complete | Implement type representations and bidirectional checking. |
| [M1B-003](tasks/M1B-003.json) | complete | Implement operator registry and exact built-in typing. |
| [M1B-004](tasks/M1B-004.json) | complete | Implement constant dependency/evaluation engine and diagnostics. |
| [M1B-005](tasks/M1B-005.json) | complete | Implement closed variants, qualified constructor patterns, usefulness, and exhaustiveness. |
| [M1B-005A](tasks/M1B-005A.json) | complete | Compare ownership, mutable-value, region, reference-counting, managed-graph, and hybrid memory/access architectures before public ownership state is fixed. |
| [M1B-006](tasks/M1B-006.json) | complete | Implement affine move state and definite initialization. |
| [M1B-007](tasks/M1B-007.json) | complete | Implement read/inout overlap and match-arm access lifetimes. |
| [M1B-008](tasks/M1B-008.json) | complete | Implement closed effect inference, contracts, and resource model. |
| [M1C-001](tasks/M1C-001.json) | complete | Implement TSG materialization, domain-separated hashes, and provenance. |
| [M1C-002](tasks/M1C-002.json) | complete | Implement primary reference interpreter with explicit fallible allocator model. |
| [M1C-003](tasks/M1C-003.json) | complete | Build the first verified-change CLI vertical proof over parse, analyze, propose, validate, apply, replay, and measured human/agent comparison. |
| [M1D-001](tasks/M1D-001.json) | complete | Implement Core SSA and verifier. |
| [M1D-002](tasks/M1D-002.json) | complete | Implement SSA interpreter and semantic-path differential generation. |
| [M1E-001](tasks/M1E-001.json) | complete | Implement structured diagnostics, completeness metadata, and repair applicability. |
| [M1E-002](tasks/M1E-002.json) | complete | Compare protocol, incomplete-program, semantic-transaction, and capability-lineage alternatives; define authority-bounded operational/quarantined convergence; then publish exact schemas and implement LSP 3.18 plus authority-pinned initialization. |
| [M1E-003](tasks/M1E-003.json) | complete | Implement bounded semantic slicing, typed-hole queries, obligation explanations, semantic-transaction validation, capability-delta reporting, and atomic patch application; then run the controlled protocol-state, invalidation, persistent-snapshot, example/structure, and explicit-ambiguity comparisons before promoting any recovered mechanism. |
| [M1E-004](tasks/M1E-004.json) | complete | Build the first 100-task source-only versus semantic-slice agent benchmark as a causal ANVL-internal comparison. |
| [M1F-001](tasks/M1F-001.json) | complete | Implement independent semantic model or mechanized executable subset and compare corpora; evaluate whether small translation/safety certificates add unique defect detection beyond mutation, metamorphic, differential, and fuzz evidence. |
| COMP0 | no task card | After M1E-004, run a separately frozen, version-pinned correction-loop comparison against relevant established and directly AI-oriented toolchains before public parity or superiority positioning. |

</details>

See [selected features and remaining gaps](#language-features) for individual language capabilities.

**8 demonstrated, 4 partial, 10 planned, 0 trials, 0 deferred, 0 declined.** [Update the comparison register](research/feature-comparison-and-prospects-2026.md#original-roadmap).

The [guide](anvl_unified_development_guide_v0_4.md) gives the dependency order
in §64, milestones in §65 and parallel work in §83. COMP0 also appears in §66.
Count it once here. **Demonstrated** covers a bounded result with a linked test.
**Partial** identifies a working piece and an open deliverable. **Planned**
means the intended result still needs evidence here. It may have design work
or prototypes elsewhere. These judgments do not renew old qualifications.

**Where to continue** — the [roadmap audit](research/feature-comparison-and-prospects-2026.md#roadmap-audit)
puts dependable feedback and a real application first. Preserve the
[small programs](examples/basics/programs/expected.json), reproduce the
16-record log limit and establish which native paths actually run. Use the
[edit and run targets](examples/basics/PERFORMANCE-GOALS.md) to guide optimization.

**Beyond the plan** — the [idea gap review](research/feature-comparison-and-prospects-2026.md#idea-gap-review)
compares nine new proposals with existing work. Start with interactions between
independent edits, weak contracts and mixed text units. These are research
choices outside the milestone and selected-feature counts.

| Outcome | Status | Evidence and limits | Next check or trigger |
| --- | --- | --- | --- |
| M0 Spec authority · W0/W0I | Demonstrated | The [bootstrap](spec/decisions/0001-authority-bootstrap.md) and generated [bindings](crates/anvl-spec/src/lib.rs) exist. [Authority cases](crates/anvl-elaborate/tests/authority_clarifications.rs) exercise selected language rules. | Reproduce the graph, bindings and obligation coverage at qualification. Check trace gaps separately. |
| M1A Syntax · W1 | Demonstrated | The [incremental tests](crates/anvl-syntax/tests/format_incremental.rs) compare clean and edited parses and check formatting. | Preserve equivalence, recovery and reuse when the grammar changes. |
| M1B Static core · W2 | Demonstrated | [Effect checks](crates/anvl-type/tests/effect_contract_resource.rs), [guards](crates/anvl-elaborate/tests/source_guards.rs), [conversions](crates/anvl-elaborate/tests/source_conversions.rs) and [functions](crates/anvl-elaborate/tests/source_functions.rs) cover specific accepted and rejected forms. | Check interactions with ownership, public interfaces and generics against the [feature inventory](research/language-feature-inventory-2026.md). |
| M1C Execution · W3 | Demonstrated | [Semantic graph](crates/anvl-semantic/tests/semantic_graph.rs) and [reference execution](crates/anvl-runtime/tests/reference_interpreter.rs) have tests. The first [change workflow](tasks/M1C-003.json) has its own bounded record. | Preserve observed values, panics, allocation failures and effect order. Reproduce change and replay results when their inputs change. |
| M1D Core SSA · W4 | Demonstrated | [Verification](crates/anvl-ssa/tests/core_ssa.rs) and [execution](crates/anvl-ssa/tests/ssa_execution.rs) cover checked IR and comparison with the interpreter. | Keep independently expected answers alongside agreement checks for each new source form. |
| M1E Agent service · W5 | Demonstrated | [Protocol tests](crates/anvl-service/tests/protocol_service.rs) exercise bounded queries and checked edits. The [100-task study](experiments/agent-usability-001/results.json) ran. A general reviewer benefit remains unproven. | Repeat controlled comparisons before promoting a new workflow. See the AI-native outcomes below. |
| M1F Independent semantics | Demonstrated | An [independent model](crates/anvl-ssa/tests/independent_semantics.rs) checks a subset. [Independent release review](tasks/RELEASE-001.json) remains open. | Extend the independent oracle with new semantics and obtain the separate review before public release. |
| M2 Portable backend · W6 | Demonstrated | [Core Wasm emission](crates/anvl-wasm/tests/emitter.rs), [Component packaging](crates/anvl-wasm/tests/component.rs) and [source cases](crates/anvl-wasm/tests/component_source.rs) have bounded coverage. [M2-006](tasks/M2-006.json) records a specific portability exercise. | Recheck actual engines, host limits and each target for expanded programs. No general target or safety qualification follows. |
| M3 Native baseline · W7 | Partial | [Scalar](crates/anvl-native/tests/shared_scalar.rs), [function](crates/anvl-native/tests/shared_function.rs) and [aggregate](crates/anvl-native/tests/shared_aggregate.rs) tests exercise shared lowering. [0053](spec/decisions/0053-cranelift-dev-backend.md) and [0054](spec/decisions/0054-shared-native-lowering.md) refine the LLVM plan. [CLI](crates/anvl-elaborate/tests/cli.rs), [native execution](crates/anvl-native/tests/native_scalar.rs) and [standalone builds](crates/anvl-elaborate/tests/standalone.rs) cover Windows MSVC and Ubuntu x86-64. [Linux Arm64 objects](crates/anvl-elaborate/tests/arm64.rs) run under emulation. [Hosted LLVM](crates/anvl-elaborate/tests/llvm_host.rs) compares checked integers through 128 bits, floats, aggregates and owned values at two optimization levels on both x64 hosts. [LLVM export](crates/anvl-elaborate/tests/llvm.rs) covers a freestanding scalar subset. | Run the [hosted Mac fixture](crates/anvl-elaborate/tests/hosted_llvm/darwin.py) on each architecture. Qualify Arm64 and macOS SDKs, worker isolation and packaging. General release code generation, translation validation and target tiers remain open. |
| M4 Bootstrap foundation · W8 | Partial | [Program tests](crates/anvl-elaborate/tests/programs.rs) run vectors, ordered maps, a string builder and [word frequency](examples/word_frequency.anvl). The compiler is still Rust. | Show a reproducible Stage-1 compiler building a meaningful subset of ANVL. |
| M5 Self-hosting · W9 | Planned | [0046](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md) sets the bootstrap direction. No Stage-2/3 certificate is recorded here. | After Stage 1, compare successive builds and exercise a diverse build path. |
| M6 Core-1 lab · W10 | Planned | The [memory and concurrency plan](experiments/memory-model-001/concurrency-comparison-plan.md) describes candidates. The portfolio and profile decisions remain open. | Compare memory, traits, concurrency and FFI candidates against distinct workloads and formal obligations before selection. |
| M7 Ecosystem preview · W11 | Planned | [Package identity research](experiments/process-018/package-identity-review.md) and the [ecosystem plan](experiments/process-018/ecosystem-validation-path.md) precede a qualified preview. | Exercise distribution, registry trust, docs, debugging, recovery and extension boundaries with pilot applications. |
| MIG0 Foreign Semantic Graph | Planned | [Migration research](experiments/process-018/migration-lessons.md) informs the design. No foreign graph and manifest are demonstrated here. | Preserve source provenance and explicitly mark unsupported constructs in a fixture. |
| MIG1 Translation pilot | Planned | The pilot still needs a selected source subset and an independent differential harness. | Compare outputs and failures on original and translated programs. |
| MIG2 Mixed builds | Planned | Cross-language dependency tracking, generated adapters and rollback remain open. | Rebuild a mixed project, change a boundary and demonstrate rollback. |
| MIG3 Safety lifting | Planned | No reviewed migration discharges the safety obligations here. | Check a rewrite against an independent oracle and retain unresolved obligations. |
| LEAN0 Runtime composition | Partial | The restricted [LLVM export](crates/anvl-elaborate/tests/llvm.rs) rejects effects and recursion. [Object checks](crates/anvl-elaborate/tests/freestanding/targets.py) verify zero imports for the telemetry validator. | Derive runtime dependencies across more programs, including operations that need runtime services. |
| LEAN1 Footprint evidence | Partial | [Telemetry tests](crates/anvl-elaborate/tests/llvm.rs) check for runtime imports. The opt-in [firmware test](crates/anvl-elaborate/tests/freestanding/boards.py) checks image and stack budgets on two emulated boards. The [kernel benchmarks](examples/basics/bench/README.md) cover other workloads. | Measure physical devices and attribute bytes, startup and memory to required features. |
| DOM0 Domain pilots | Planned | The guide's reference applications are candidates. Two qualified packs for different profiles remain open. | Reproduce two useful vertical slices against their respective profile limits. |
| COMP0 Cross-language comparison | Planned | [M1E-004](tasks/M1E-004.json) compares workflows inside ANVL. A version-pinned comparison across languages is outstanding. | Freeze matched correction tasks and report correctness, costs, latency, memory, failures, security, maintainability and review burden. |
| ADOPT0 Developer preview | Planned | The [agent workflow pilot](experiments/agent-workflow-closure-001/README.md) leaves the preview bundle and external pilots open. | Test versioned documentation and skills against a no-skill control across agents, then report startup, enterprise and regulated pilots. |

### Reading the native and application plans

**Windows native execution, December 13, 2026.** A per-user installation
of MSVC `14.44.35207` and Windows SDK `10.0.26100.0` matched all ten
Windows [SDK hashes](crates/anvl-native/src/shared/native-sdk.json)
including Clang and the linker. The [SDK lookup](crates/anvl-native/src/dev_sdk.rs)
selects one layout with matching header versions before checking the pins.
The x64 release CLI returned 42 with `--native-opt none` and `speed`.
Both modes matched the interpreters on the ten [telemetry cases](examples/telemetry-validation/browser/build.mjs).
Across all 19 [example suites](examples/basics/run.py), 496 of 496
settled cases passed. Both native modes matched all 313 values and 57
panics. The other 126 cases checked rejection. With provisional probes
included, 405 of 406 expected executions reached native comparison and
matched. Function-value case 17 stopped at `O4002` as on Ubuntu.
At `cc69372` the [standalone command](crates/anvl-elaborate/src/bin/anvl/build.rs)
rejected Windows builds. It now packages a Windows x64 PE executable with
its source and linked worker. Launch still goes through AppContainer.
With no compiler on `PATH`, the packaged telemetry validator returned 0,
1 and 4 for in-range, invalid and above-range readings at each optimization
level. The [standalone tests](crates/anvl-elaborate/tests/standalone.rs)
cover corruption, overwrite refusal, checked panics and the 65,536-byte UTF-8 limit.

The Windows x64 host also cross-compiled the CLI for x86 and Arm64.
The x86 interpreter returned 42 on the quickstart and passed all 46
settled basic probes and all 11 programs (600-second per-program timeout
for the debug build). It rejected `--native` as expected. The Arm64 PE
header was checked, with execution still unverified.

**Hosted LLVM, December 13, 2026.** On Ubuntu x86-64, both optimization
levels matched all 370 executable settled probes, including 313 values
and 57 panics. The other 126 settled probes check rejection. The
[array regression](crates/anvl-elaborate/tests/llvm_host.rs) checks
that the insertion sort uses one 4,000-byte array slot and keeps bounds
checks. Full sieve and heapsort now run on both x64 hosts. The
[Windows measurements](examples/basics/bench/README.md#compact-packages-december-13-2026)
separate process time from worker execution and clean builds.
Clang produced hosted Mach-O objects for Intel and Apple Silicon at both
levels. The [Mac driver](crates/anvl-elaborate/tests/hosted_llvm/driver.c)
still needs native execution on each architecture.

**Freestanding LLVM, December 13, 2026.** The [same validator](examples/telemetry-validation/validator.anvl)
passed all 67,108,864 input tuples against an independent [C oracle](crates/anvl-elaborate/tests/freestanding/host.py)
at both `-O0` and `-O2` on Windows x64 and Ubuntu x64. Clang 23.1.3 and
18.1.3 each produced 26 objects across 13 targets with no runtime imports.
The [cross-target checks](crates/anvl-elaborate/tests/freestanding/targets.py) distinguish object
inspection from Linux user-mode QEMU execution on Arm64 and RISC-V 64.

The [board harness](crates/anvl-elaborate/tests/freestanding/boards.py)
also ran 5,120 readings per board per level with Ubuntu LLVM 18 and QEMU 8.2.2.
The Cortex-M3 image used 572 and 300 bytes at the two levels, the RISC-V 32
image 692 and 302 bytes. Summed static frames were 140 and 24 bytes on Cortex-M3,
192 and 64 bytes on RISC-V 32. Figures include the driver and exclude ELF
container overhead. All four stack canaries survived. These are bounded
examples. No inference about physical deadlines, interrupts, energy, general
stack bounds or an LLVM-wide speedup follows. [Reproduction commands](README.md#reproduce-the-portability-checks)
include the remaining execution gaps.

**Linux Arm64 object emission, December 13, 2026.** The opt-in
`native-arm64` feature emits Armv8-A ELF objects. The [C test driver](crates/anvl-elaborate/tests/arm64/checked_pair.c)
ran two programs with QEMU's Cortex-A53 model at `none` and `speed`.
Each mode checked all 65,536 pairs of `u8` operands per program. Addition
produced 32,896 sums and 32,640 overflow panics. Guarded subtraction
produced 32,896 differences and 32,640 panics carrying the expected UTF-8
literal. This covers the complete input domain of these two programs.

The [full-system test](crates/anvl-elaborate/tests/arm64/guest.py)
boots a Linux kernel without network adapters or shared drives. A
[test parent](crates/anvl-elaborate/tests/arm64/guest.c) checks the real
worker's startup protocol, sandbox readiness, output and exit. Both modes
passed the quickstart and all ten telemetry cases with Cranelift and LLVM.
LLVM also passed four [mixed numeric and allocation cases](crates/anvl-elaborate/tests/hosted_llvm/mixed.anvl)
per level. Run the [explicit emulator
commands](README.md#five-minute-quickstart) to repeat these results.
Ordinary CLI tests do not boot a guest. Hardware execution, performance,
Arm64 standalone packaging and the general correctness of generated code
remain unverified.

**Ubuntu native linking restored, December 13, 2026.** The
[SDK manifest](crates/anvl-native/src/shared/native-sdk.json) now pins
GCC `13.3.0-6ubuntu2~24.04.2`. The three updated files matched the contents
of the Ubuntu packages verified against the signed archive index. All twelve
SDK hashes matched on the host. A fresh [CLI comparison](crates/anvl-elaborate/tests/cli.rs)
ran both native modes directly and returned 42 for the quickstart. The
[telemetry validator](examples/telemetry-validation/validator.anvl)
also ran standalone with no compiler on its search path. It returned 0 at
the lower bound, 1 when invalid and 4 above the upper bound.

The [example runner](examples/basics/run.py) with `--compare-native`
and `--compare-lowered` passed all 496 settled cases across 19 suites.
All 370 expected returns and panics matched across engines. The other 126
were expected rejections. Including provisional cases, 405 of 406 expected
executions reached native comparison and matched. The checker rejected
[function-value case 17](examples/basics/fn_values/17_copy_function_value.anvl)
with `O4002` before execution. Substituting only the older `crtbeginT.o` in
an isolated check still blocked linking while the interpreters returned 42.

**Why it broke.** Ubuntu automatically updated GCC 13 from package revision
`24.04.1` to `24.04.2`. The driver, `crtbeginT.o` and `crtend.o` changed.
At compiler revision `166936e` the linker rejected `crtbeginT.o` because
its hash was `fe40abc9…` and the manifest required `42171a80…`. Previously
built tests failed three shared-function cases, two standalone cases,
fourteen native scalar cases and seven heap cases. A fresh
[build](crates/anvl-native/build.rs) with mismatched pins disables native
linking and leaves the interpreters available. Use `--compare-native`
to require execution at both optimization levels.

Before the pin update, a read-only copy of the original GCC package files
restored all twelve matches in isolation. **All 30 targeted tests passed
both with that older SDK and directly on the updated host.** Neither run
skipped any of these tests. They included the quickstart,
16 [native scalar](crates/anvl-native/tests/native_scalar.rs),
4 [function](crates/anvl-native/tests/shared_function.rs),
7 [heap](crates/anvl-native/tests/shared_heap.rs) and
2 [standalone](crates/anvl-elaborate/tests/standalone.rs) tests.

The [native proposal](experiments/native-backend-001/proposal.md) predates
the shared lowering. M3-001 has [admission checks](crates/anvl-native/tests/admission.rs).
M3-002 and M3-003 have the lowering tests above. M3-004 has [heap tests](crates/anvl-native/tests/shared_heap.rs).
These leave the production exits open. In particular, source debugging and
reproducible builds (M3-005), per-target SDK qualification (M3-006) and
optimization and validation evidence (M3-007) still need separate checks.

For §69, the verified-change CLI has a bounded record under M1C. The everyday
CLI has calculator and stats examples. The portable component work has the
M2 tests. The loopback demo uses a Rust host and leaves native persistence,
load and recovery open. The collections library only covers part of the
self-hosted toolchain. The remaining portfolio and both focused conformance
programs still need evidence for their full workloads.

<!-- test crates/anvl-elaborate/tests/authority_clarifications.rs 983CA43ED481B33F03F5AA47A4492A9E2D45CA89830221BD4CB8D8D0B92437A5 -->
<!-- test crates/anvl-syntax/tests/format_incremental.rs 608C155350B63C0DA51121CE5953990DF4D87D679F729600F4AE203C87DD1973 -->
<!-- test crates/anvl-type/tests/effect_contract_resource.rs 93AFF3757662274058A8B5722FB75CA5A5B24B8F63D057CAC90DAF6565D41117 -->
<!-- test crates/anvl-elaborate/tests/source_guards.rs A2D6CABCB0927FA1DF53B98AC99F769435C10175F28AAF0D8FF9139CC51FD591 -->
<!-- test crates/anvl-elaborate/tests/source_conversions.rs 25C73EFEF92A7D0D8C69DDAF88B9A610AD8F57D1FEBBC1F1CD928BCA4B371D4C -->
<!-- test crates/anvl-elaborate/tests/source_functions.rs 480BC6D92FE6D50A34AF544CDCD0A0475BCDCC9F96B5A8A24A7C10CF94413E3E -->
<!-- test crates/anvl-semantic/tests/semantic_graph.rs ADFE7C8B173F59E53E676F1B91033BC4F51152EFDC80635F93BE20CCB2CA5A3F -->
<!-- test crates/anvl-runtime/tests/reference_interpreter.rs 9D3023E937407461D4A786CE0BAADF68C06F1D514693267E2B4BBE1B5A599E03 -->
<!-- test crates/anvl-ssa/tests/core_ssa.rs C118C209437327463242ED0732C4DC817C6A02B2C33D1A6ECBE6F3F42D61CF6A -->
<!-- test crates/anvl-ssa/tests/ssa_execution.rs F5782C8C4FC0FB82A71A4166E4963F3BD033F6DC791EDC979EC0285D67505F2A -->
<!-- test crates/anvl-service/tests/protocol_service.rs 86DDB84C9B1859DF6CBE65F6B2B7D069FA2242E9CD17E418B95FC9A7D189B04C -->
<!-- test crates/anvl-ssa/tests/independent_semantics.rs A58EC8F88B194368A28C7846F580B49B8C8E5891291A1BB2D8F65F434D66F793 -->
<!-- test crates/anvl-wasm/tests/emitter.rs E0C0FF92F61BCA3DC524DA7D41136AE47495D339188D1D1410198CB833327E6B -->
<!-- test crates/anvl-wasm/tests/component.rs BF2FDA34A92725A5D10261FE8EC5474946E9A0FBCE719018A1E53F19C603B7D9 -->
<!-- test crates/anvl-wasm/tests/component_source.rs 21834D3A768706130CB65E2D461AE20AD7EACC784445DAF61D98BE4864DBBCC5 -->
<!-- test crates/anvl-native/tests/shared_scalar.rs 952E64F555D728CA629DFE629FD421240800DE7EEA75596146CC4ED26CB055E2 -->
<!-- test crates/anvl-native/tests/shared_function.rs 95FBA5F970587B6862F72F21BE3AAAD92496C026984F4F48C7A6B83BB5F3C3A6 -->
<!-- test crates/anvl-native/tests/shared_aggregate.rs 51A050F50616AEA8B611E6310580F7A789572F15C4B98DA8EED09E9782CDF848 -->
<!-- test crates/anvl-elaborate/tests/cli.rs E72FA2366B47C76EBF11EAA991E11869A21C3EF18DE3F5882AE2B615FE6B9514 -->
<!-- test crates/anvl-native/tests/native_scalar.rs 9AB60E683CF335A194952F1C374A4510ABC0BACB38C257631C261DFC0F35F55B -->
<!-- test crates/anvl-elaborate/tests/standalone.rs 06969330E93D393325E2BF594357184B2C8B60B94E1F8A9612CB0A461408AAA8 -->
<!-- test crates/anvl-elaborate/tests/arm64.rs 8F812923DB619E527FCEFB944D55249E621EE9D1BB9FD69F8B02D499F084585F -->
<!-- test crates/anvl-elaborate/tests/llvm_host.rs 22F51675DC34671438F0F34336F13EA10180253C6B5609E91250046148880198 -->
<!-- test crates/anvl-elaborate/tests/llvm.rs 613F88159FAA94639236A0F1BBAB3479E4C61BBE777C67DE953F99CF45CA6FBD -->
<!-- test crates/anvl-elaborate/tests/programs.rs 9E6CE4B8C5CF49A8B53DAB91BD094451E020A40EF41FA9B1F9182A6430CFB960 -->

<details>
<summary>Original milestone exit gates and parallel workstreams from guide §§65 and 83</summary>

| Milestone | Deliverable | Exit gate |
| --- | --- | --- |
| M0 Spec authority | Graph, generators, schemas, rules, obligations, task/evidence formats | All assets validate, hash, and reproduce; no orphan rule/obligation |
| M1A Syntax | Lexer, reuse-aware incremental lossless parser, formatter, bounded recovery | Grammar/syntax coverage, clean/incremental and parse/format/parse equivalence, idempotence, reuse, progress, and deterministic budget behavior |
| M1B Static core | Resolution, types, operator matrix, constants, matching, ownership, effects/contracts/resources | Shared-obligation and ownership/memory gates pass before dependent representations; all rule obligations and stable diagnostics |
| M1C Execution | TSG, primary interpreter, PanicInfo/resource boundary, effect trace, first verified-change vertical proof | Semantic-identity gate and runtime conformance under declared assumptions; vertical proof results reproduced |
| M1D Core SSA | Builder, verifier, SSA interpreter | Primary interpreter differential equality |
| M1E Agent service | LSP 3.18, exact semantic-transaction protocol, holes, bounded slices, structural patches, lifecycle capability deltas; bounded protocol, invalidation, ambiguity, and augmentation experiments | Protocol, incomplete-program, capability-lineage, human/agent, security, and authority gates plus benchmark; recovered candidates beat ordinary baselines before promotion |
| M1F Independent semantics | Second interpreter/model or mechanized Core semantics; evaluate small translation/safety certificates with mutation and metamorphic oracles | Agreement and independence dossier; any added certificate reports unique defect detection, trusted base, artifact, and build cost |
| M2 Portable backend | WebAssembly Component backend, restricted Core WebAssembly embedded/assured experiment, and portable artifact contract | M1F complete; backend differential, capability/resource-bound, and target tests; no safety-critical or flight claim beyond reproduced evidence |
| M3 Native baseline | MLIR/LLVM x86-64 and AArch64 Windows/macOS/Linux artifacts | Translation validation, semantic-path fuzzing, Tier evidence |
| M4 Bootstrap foundation | Dynamic collections, deterministic build system, Stage-1 compiler | Compiler builds meaningful subset of itself |
| M5 Self-hosting | Stage-2/3 convergence and diverse-build path | Bootstrap certificate passes |
| M6 Core-1 lab | Memory/provenance, traits, concurrency, FFI candidate experiments; evidence-qualified memory and concurrency portfolio | Formal obligations, decision dossiers, Pareto/profile recommendations; no mechanism without a distinct measured workload region |
| M7 Ecosystem preview | Package manager, source/OCI distribution, secure registry metadata, authority-derived human and machine-readable docs, debugger/profiler and capability-gated runtime inspection, versioned-data/recovery and safe-extension experiments, proof applications | Security, migration, crash/fault, retention/privacy, support, and user-study gates |

```text
MIG0  Foreign Semantic Graph, statuses, provenance, and migration manifest
MIG1  One bounded source-language pilot plus source/target differential harness
MIG2  Mixed-language build graph, generated adapters, and rollback workflow
MIG3  Safety-lifting and idiomatization tools with explicit obligation discharge
LEAN0 Freestanding core and reachability-based runtime composition
LEAN1 Footprint benchmark corpus, budgets, and size/runtime explanations
DOM0  Two evidence-qualified pilot packs from different profiles
COMP0 Version-pinned cross-language correction-loop comparison after M1E-004, including correctness, total cost, latency, memory, failures, security, maintainability, and review burden
ADOPT0 Developer-preview bundle with authority-derived machine-readable docs and portable version-matched skills tested across agent families against a no-skill baseline, plus startup, enterprise, and regulated/public-sector pilots
```

</details>

## AI-native delivery

**4 demonstrated, 7 partial, 0 planned, 2 trials, 3 deferred, 3 declined.** [Update the comparison register](research/feature-comparison-and-prospects-2026.md#ai-native-delivery).

The [telemetry comparison](README.md#see-which-callers-might-change)
now runs locally. Changing `>=` to `>` in `in_range` changes `main` from
0 to 4 at the lower bound. An invalid reading still returns 1 and an
interior reading still returns 0. The report labels possible direct callers
separately from observed results.

In a temporary [stats parser](examples/stats/main.anvl) copy, raising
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

These outcomes follow the [existing feature and experiment routes](research/feature-design-evidence-audit-2026.md#executable-trace-routes).
**Demonstrated** covers only the linked behavior. **Partial** has a working
piece and a named gap. **Planned** has an accepted direction. **Trial** is an
unselected comparison. **Deferred** needs a trigger. **Declined** is outside
the current direction. A closed task alone cannot promote a row.

| Outcome | Status | Evidence and limits | Next check or trigger |
| --- | --- | --- | --- |
| Review changed behavior · P03/B8 | Partial | [CLI tests](crates/anvl-elaborate/tests/programs.rs) cover direct callers, inferred effects, contract edits, generic copy counts and observed results. A later failed case withholds the whole report. [Service tests](crates/anvl-service/tests/protocol_service.rs) distinguish failed builds, real removals and undeclared I/O. | Measure review quality. Indirect targets, constant and type dependencies, permissions and remaining panic checks are open. Resolve the [schema](spec/schemas/protocol-payloads-v2.schema.json) mismatch between effect names and hashes before claiming wire compatibility. |
| Checked source edits · P02/B8 | Demonstrated | The [service tests](crates/anvl-service/tests/protocol_service.rs) cover one open document, checked anchors, external test approval, atomic apply and read-only replay. | Preserve rejection of stale edits, double application and substituted replay input when extending scope. |
| Human, hybrid and agent views · P09/B8 | Partial | [Bounded queries and typed holes](crates/anvl-service/tests/protocol_service.rs) expose compiler facts. A unified editing and review experience is open. | Compare ordinary source, automatic annotations, structured edits and compact views. Keep one readable source, preserve comments and show the exact diff. Test stale context and ambiguous edits. |
| Agent and reviewer benefit · F34/B8 | Trial | The [original study](experiments/agent-usability-001/results.json) recorded 63 vs 65 secure successes per 100. [Tool nonuse and grading defects](experiments/agent-workflow-closure-001/README.md) limit inference. | On matched tasks measure secure completion, tool use, missed changes, false alarms, total tokens per verified change and human review time. Compare prompts and skills against no extra guidance. |
| Fast edit feedback · F32/B8 | Partial | [Resident compiler tests](crates/anvl-elaborate/tests/source_functions.rs) compare reused function bodies with fresh checks and exercise changes to signatures, effects and offsets. [Worker parity](crates/anvl-elaborate/tests/parallel.rs) covers deterministic compilation. Lowering and admission still run on every edit. | Compare [fresh and resident checks](crates/anvl-elaborate/examples/recheck.rs) on valid and invalid edits. Measure diagnosis and rerun separately against the [300 ms rebuild and 1 s edit-to-run targets](examples/basics/PERFORMANCE-GOALS.md). |
| Effect and contract checks · F24/B6 | Demonstrated | [Closed effect checks](crates/anvl-type/tests/effect_contract_resource.rs) and [executable contracts](crates/anvl-elaborate/tests/source_contracts.rs) cover bounded inference, rejection and runtime failure. | Preserve rejection of hidden I/O and the failing clause and evaluation order when lowering changes. |
| Project architecture rules · F18/F24/B9 | Partial | [Import visibility](crates/anvl-resolve/tests/resolution.rs) and effect checks constrain programs. Projects still need a way to express allowed dependency directions. | Try a tooling rule on a real application. Reject a visible yet forbidden dependency and a new I/O call hidden by unchanged document-wide effects. Accept a legal neighboring change. |
| Restricted execution · F33/B7 | Demonstrated | [Grant checks](crates/anvl-host/tests/contract.rs) and [worker tests](crates/anvl-host/tests/worker_protocol.rs) cover the test echo capability, bounded execution and revocation. | Preserve committed effects, reject expired or revoked authority and keep cancellation distinct from exhaustion. Qualify OS isolation separately. |
| Agent identity and delegation · P02/P06/B7 | Partial | [Host grants](crates/anvl-host/tests/contract.rs) bind an artifact. [Test approval](crates/anvl-service/tests/protocol_service.rs) does not authenticate a real principal. | At the next action boundary, test principal and tenant changes, narrower delegation, budgets, revocation and lost replies. A proposer cannot authorize itself. |
| Trace conformance · P08/B10 | Trial | [Worker histories](crates/anvl-host/tests/worker_protocol.rs) give a baseline. A temporary Python check at `166936e` matched 90 runs and rejected 288 altered copies. The check was not retained and [Spock](https://github.com/leostera/spock) was not run. | Compare an independent model, TLC and Spock on identical histories. Accept both legal race winners. Reject missing, duplicate, wrong-value and post-revocation effects even with the same final status. Retain the smallest failing input and compare cost. |
| Deterministic simulation · F25–F27/B5 | Deferred | [Scripted host calls](crates/anvl-runtime/tests/live_dispatch.rs) exercise callbacks. The [scheduling comparison](experiments/memory-model-001/concurrency-comparison-plan.md) remains open. | When a real concurrent consumer needs it, control time, randomness, scheduling, I/O and allocation failure. Replay a failing seed against an independent history and check real targets separately. |
| Independent semantic checks · F32/B10 | Demonstrated | [Fixed expectations and a read-to-take mutation](crates/anvl-ssa/tests/independent_semantics.rs) check both interpreters. [Lean coverage](spec/decisions/0037-bounded-mechanized-assurance-bridge.md) has seven scoped obligations. | Keep independent answers and reject meaningful mutants. Extend proofs only with an explicit statement, assumptions and correspondence to executable behavior. |
| Application regressions · F32/B10 | Partial | [CLI tests](crates/anvl-elaborate/tests/programs.rs) cover signed endpoints, both just-outside errors and Windows newlines. They caught both widened limits and the [merged defect](research/feature-comparison-and-prospects-2026.md#idea-gap-review). [Runner regressions](crates/anvl-elaborate/tests/testing_cli.rs) check that reversing the bank rejection order yields the shortest failing trace `FW`. | Compare merged-only testing with checking each parent as well. Keep the extra work only if it catches missed interactions or shortens diagnosis. Track [quality experiments](experiments/process-018/quality-metrics.md) separately. |
| Predictable resource costs · F19/F33/B10 | Partial | [Affine flow](crates/anvl-type/tests/affine_flow.rs) checks moves. [Storage policy](spec/decisions/0023-profile-explicit-memory-architecture.md) excludes implicit collectors. These facts do not bound latency. | Compare equivalent checked workloads across supported targets. Report shipped bytes including adapters, startup, throughput, p95/p99, peak and steady memory, allocations and unsupported cases. |
| Bounded refinements · F24/B6 | Deferred | [Executable contracts](spec/decisions/0026-bounded-closed-effects-contracts-resources.md) cover a restricted expression set. | When a real invariant repeatedly needs runtime checks, compare a bounded proof with the existing contract. Measure checking time and diagnostic quality. |
| General effect handlers · F24/B6 | Deferred | [Closed effects](spec/decisions/0026-bounded-closed-effects-contracts-resources.md) remain the baseline. | Require an application where ordinary composition fails. Test cleanup, cancellation and authority before considering an extension. |
| Separate agent language · P09/B8 | Declined | [Common operations](spec/decisions/0009-lifecycle-wide-agent-plane.md) support readable source. | Revisit only if compact views lose on verified changes without offsetting human review, safety or maintenance benefits. |
| Code Access Security on every call · F33/B7 | Declined | [Host mediation](spec/decisions/0042-capability-sealed-restricted-host.md) checks protected operations. | Require a specific authority gap that scoped grants, static checks and isolation cannot cover. |
| Temporal logic in Core · P08/B10 | Declined | [Independent assurance](spec/decisions/0037-bounded-mechanized-assurance-bridge.md) keeps proof tools outside ordinary execution. | Keep liveness, history, refinement mappings and probabilistic models in verification tools unless a consumer demonstrates a need for language semantics. |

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

The [idea gap review](research/feature-comparison-and-prospects-2026.md#idea-gap-review)
adds three questions to ask of an agent's change. Can it conflict with another
passing edit? Can a wrong result satisfy the contract? Which input actually
supplied a reported value? The review gives examples and cheaper alternatives.
If a trial earns a place here, update its existing outcome or feature owner
and link back to the trial. The counts above cover the delivery table only.

<!-- test crates/anvl-elaborate/tests/parallel.rs 36B62D887C126987A370487C516F0BF7A53B86E5D5035F5B92CFC6317054931D -->
<!-- test crates/anvl-elaborate/tests/source_contracts.rs 0599D33054899AA1896E841A349290E346D8D27BACC94A2E9EA5FB350D68FCBD -->
<!-- test crates/anvl-resolve/tests/resolution.rs 931CDB70AF3B37089EA6EE134CB64B65730DC9AA95E30E62F039A9216D35283A -->
<!-- test crates/anvl-host/tests/contract.rs 8263927B4BE8B3C71385DFE3EF2D652360339FF0A3C0941FD35F49CEF027797B -->
<!-- test crates/anvl-host/tests/worker_protocol.rs EB6DEAFE8006D3E66478282D42650D64B1E55585D9F821E12EA2024917CAA01F -->
<!-- test crates/anvl-runtime/tests/live_dispatch.rs 2AA7F02FAAC62AEE36910E4CF6581C707876D1FDA9C7FA808ED412507A9E7837 -->
<!-- test crates/anvl-elaborate/tests/testing_cli.rs 1162E8C4834F5C10E940A5434D543434DD6AF9B849D8FE1310265D5060070316 -->
<!-- test crates/anvl-type/tests/affine_flow.rs 36D275D8D251E30CCD92D23732EE584EDD26ECE035F529985ADEDB7CD9660C42 -->

## Open tasks

Statuses come directly from task cards. Dependency warnings also appear for completed cards below.

| Task | Status | Scope | Dependencies not recorded complete | Recorded quality |
| --- | --- | --- | --- | --- |
| [LOG-002](tasks/LOG-002.json) | in_progress | Connect accepted control flow and data operations needed by a source-written parsing kernel. | none recorded | [pending](evidence/quality/LOG-002.json) |
| [LOG-003](tasks/LOG-003.json) | in_progress | Implement ANVL-source JSON-line parsing, validation, filtering and bounded aggregation. | LOG-002 (in_progress) | [pending](evidence/quality/LOG-003.json) |
| [LOG-004](tasks/LOG-004.json) | in_progress | Deliver the log CLI with an approved minimal streaming host adapter and deterministic output. | LOG-003 (in_progress) | [pending](evidence/quality/LOG-004.json) |
| [LOG-005](tasks/LOG-005.json) | planned | Qualify useful source-written log analysis and publish reproducible results and native handoff. | LOG-004 (in_progress) | not recorded |
| [M3-001](tasks/M3-001.json) | in_progress | Admit checked native inputs and qualify a closed x86-64 Linux target/tool/private-ABI boundary for the bounded log-delivery native path. | none recorded | [pending](evidence/quality/M3-001.json) |
| [PROCESS-015](tasks/PROCESS-015.json) | in_progress | Make the existing indexed-write allocation qualification a live aggregate gate, require per-slice quality review, and audit process enforcement gaps without claiming unimplemented automation. | none recorded | [pending](evidence/quality/PROCESS-015.json) |
| [PROCESS-016](tasks/PROCESS-016.json) | in_progress | Close the process-audit gaps and qualify high-risk existing feature slices through evidence reconciliation, test-first enforcement and measured improvements before further feature expansion. | none recorded | [pending](evidence/quality/PROCESS-016.json) |
| [PROCESS-017](tasks/PROCESS-017.json) | in_progress | Audit self-confirming and vacuous test patterns, strengthen confirmed weak checks, and require oracle/fault-sensitivity evidence at future slice qualification. | none recorded | [pending](evidence/quality/PROCESS-017.json) |
| [PROCESS-018](tasks/PROCESS-018.json) | in_progress | Make the concurrency and soundness comparison actionable, audit planned language capabilities and cross-cutting designs, consolidate document navigation and reusable pressure-test/compiler-testing/migration processes, carry forward source-backed migration lessons and language-selection capability requirements at named consumer gates, and perform the owner-requested line-by-line documentation review with explicit coverage and unresolved findings. Finish audit dispositions, detect unlinked Markdown drift, and generate one cascading progress dashboard from existing task, quality, feature and application owners. | none recorded | [pending](evidence/quality/PROCESS-018.json) |
| [RELEASE-001](tasks/RELEASE-001.json) | in_progress | Obtain a genuine independent technical review of the fixed release candidate and M1F semantic-assurance packet before ANVL's first public release or any independent-review or independent-reproduction claim. | M7-GATE (no task card); ADOPT0 (no task card) | [pending](evidence/quality/RELEASE-001.json) |

## Current application execution

Owner: [LOG delivery plan](experiments/log-cli-001/plan.md#current-execution). Only its current section is reproduced; dated evidence stays dated.

### Native stream and standalone peers — 2026-12-22 (F417)

F416 Windows LOG 4,096 groups took 43.44 ms median resume-to-exit versus 12.73 ms
checked Rust and 10.72 ms Go (16 measured launches per cell). Profile parsing,
accounting and data movement there first, then CSV. Count dynamic proof and meter
site visits. Grouped debits must preserve first failing limits, prefix counters
and peaks, panic order and output. Require one-short, exact-fit and intervening
overflow controls and retain ordered fallback.

Blood v0.0.19 is a separate Linux standalone peer without ANVL resource accounting.
Compare on the same OS and preserve containment differences. Partial OS write
failure remains unverified for Blood CSV. Keep exact fixtures, stops and diagnostics.

### CSV admission boundary — 2026-12-21 (F299)

Windows release, W64, supplied handles, `ElementChargeV2`. Replay the
[323-row controls](crates/anvl-host/tests/log_cli_adapter.rs#L599)
with the F163 command below. For the two scratch holdouts (not permanent
tests), use the same `csv_delivery` profile with one-byte reads: `name,value\n`
then **n** copies of `a,0\n`. Check each write against `{"name":"a","value":0}\n`
and require empty stderr. Counts below are reads/writes/stdout bytes/flushes
and host attempts/dispatches/responses.

| Rows and mode | Observed admission nodes | I/O | Calls | Outcome |
|---|---:|---|---|---|
| 323 default Shared | 16,000,000 | 1116/276/6348/0 | 1392/1392/1391 | Response stop, ordinal 1391 |
| 323 opt-in SharedBuffers | 6,698,119 | 1304/323/7429/1 | 1628/1628/1628 | Validated u8 zero |
| 775 opt-in | 15,980,391 | 3112/775/17825/1 | 3888/3888/3888 | Validated u8 zero |
| 776 opt-in | 16,000,000 | 3115/775/17825/0 | 3891/3890/3890 | Request stop, ordinal 3890, before the final write |

Opt-in completion costs `19,804 + (11 + 4n) × 4,107 + n × 4,108 + 10`
nodes (setup, data, writes, EOF and flush): **16,000,927 projected** at
776, not the [historical F161 success](experiments/log-cli-001/results.json). Both stops verified
the expected `Admission(Limit(Nodes))` boundary and `HostRequestMismatch`
marker, not successful delivery. This is not a CLI or general row limit.
No activation, charge or limit change. See [performance priorities](examples/basics/PERFORMANCE-GOALS.md#work-to-verify-next).

### CSV byte traversal and row output — 2026-12-19 (F200)

On Windows x64, the reference worker now checks byte runs together and
writes plain names directly. Names needing JSON escapes still use the
quoting path. Four balanced rounds gave these median Job times in ms.

| CSV | Before | Combined | Buffered Rust | Buffered Go |
| --- | ---: | ---: | ---: | ---: |
| 10,000 simple rows | 3078 | 1900.5 | 37 | 35 |
| 1,000 varied rows | 446.5 | 468.5 | 32.5 | 37 |

Both workers produced exact bytes and flushed. The varied median rose
despite lower work counts. The 100,000 and million-row deliveries still
exhausted the transition limit in the earlier checks. See [results](experiments/log-cli-001/results.json)
under `LOG-004-current.integration_f200` for all four rounds and the native
lowering blocker. The timing tools are local scratch. Replay the batch
boundary and late error check from the repository root.

```sh
cargo test --offline --release --locked -p anvl-host --test log_cli_adapter csv_exact_batch_and_one_byte_over_drain_before_late_number_error -- --exact
```

F201 tested the same varied input in all six launch orders. Median Job
times were 545 ms originally, 547 ms with runtime changes alone and
444.5 ms with the renderer change too. The combined worker used less
elapsed and CPU time in every round. The earlier slowdown did not recur.
Runtime-only timings remain inconclusive. See `diagnostic_f201` in the results.

### Local slots and borrowed instructions — 2026-12-18 (F192)

The reference interpreter borrows instruction lists from the checked graph.
It prepares local slots when building the graph and allocates storage on
insertion. A dormant 4,096-binding example again requested 704 bytes during
execution. A high first slot can still allocate the preceding slots.

Windows CSV results were mixed. Across six pairs, median Job time rose from
3,106 to 4,126.5 ms for 9,000 rows and fell from 4,734 to 2,761.5 ms for
10,000. The 9,000-row regression remains open. Work charges and both larger
delivery failures were unchanged. See [results](experiments/log-cli-001/results.json) under
`LOG-004-current.integration_f192` for the samples and limits of the comparison.
Replay the allocation guard from the repository root.

```sh
cargo test --offline --release --locked -p anvl-runtime --lib environment::tests::dormant_slots_allocate_only_on_prepared_insert -- --exact
```

### Interpreter validation and depth counts — 2026-12-18 (F179)

The reference interpreter now checks the root value before allocating a
traversal stack and batches depth counts for consecutive values at the same
depth. It still visits every value. With 4,096 preallocated scalar inputs,
validation requested zero temporary bytes, down from 65,536.

On Windows the median Job time for 10,000 simple CSV rows fell from 4,210
to 2,842 ms across three pairs. One pair took longer. Work charges and both
larger stops stayed identical. See [results](experiments/log-cli-001/results.json) under
`LOG-004-current.integration_f179` for the local profiles and peer comparison.
Replay the allocation guard from the repository root, then use the file
case below to check delivery.

```sh
cargo test --offline --release --locked -p anvl-elaborate --features cli --test reference_call_snapshots scalar_input_shape_avoids_temporary_allocations -- --ignored --exact --nocapture --test-threads=1
```

### CSV row rendering — 2026-12-18 (F170)

Writing the two fixed JSON keys directly saved 324 interpreter transitions
per row on both profiled inputs. With the same limits, the Windows worker
now converts 10,000 simple rows and flushes all 230,000 bytes. Previously
it stopped after 9,925 rows. The larger program costs 1,267 more admission
nodes once per run. Stream charges are unchanged.

Build the worker and replay the file case from the repository root.
See [results](experiments/log-cli-001/results.json) under `LOG-004-current.integration_f170`
for the larger stops and the separate Rust, Go and Python comparison.

```sh
cargo build --offline --locked --release -p anvl-host --example anvl-log-worker
python -B -c "import sys,tempfile,pathlib; sys.path.insert(0,'experiments/log-cli-001/live-cli'); import csv_tests as t; d=tempfile.TemporaryDirectory(); r=t.run_case(pathlib.Path(d.name),*next(c for c in t.cases() if c[0]=='repeated-10000-file')); print(r); sys.exit(0 if r['passed'] else 1)"
```

### One admission charge per private stream byte — 2026-12-18 (F163)

In Windows release tests with supplied handles, the explicit `SharedBuffers`
route checked every fixed buffer slot once, including read padding. With
one-byte reads it delivered all 323 CSV rows and flushed at 6,695,031
nodes. The default still stops after 276 rows at the same 16 million
node limit. Admission counts measure logical work, not elapsed time.

The worker, receipts, grants and defaults remain unchanged. Escaped LOG
inputs still face separate element and transition limits. See [results](experiments/log-cli-001/results.json)
under `LOG-004-current.integration_f163` for the boundary trials. Replay
the permanent controls from the repository root with

```text
cargo test --offline --release --locked -p anvl-host --test log_cli_adapter fragmented_csv -- --nocapture --test-threads=1
```

### Byte admission and workload budgets — 2026-12-18 (F157)

F155 reuses the checked byte type while validating every byte. On Windows,
2,048 admissions of a 4,096-byte read result took a median 37.51 ms across
four release trials, down from 416.75 ms at identical charges. This measures
validation alone. F152 kept the original LOG parser. Both escape shortcuts
hit T3007 in the extra-render test, even after trying the direct decoder
without the unused startup fixture. See [results](experiments/log-cli-001/results.json) under
`LOG-004-current.integration_f157` for failures, controls and calculations.

**Provisional guidance.** Size finite budgets by workload. In order, the
figures below count transitions, value elements and logical bytes.

- Keep local development `run` at 1 billion, 1 billion and 2 billion.
  Keep both engines and exact boundary cases in Commit and Milestone.
- Keep small `serve` requests at 1 million, 1 million and 64 MiB with
  4 KiB input. The [offer query](examples/offer-query/check.py)
  justified trying 1 million, 32 million and 256 MiB for that program
  alone. Logical bytes do not measure RAM.
- Keep bounded LOG regressions at 16 million, 768 million and 1 GiB.
  Separately enforce the Windows Job limits of one process and 1 GiB,
  the 60-second deadline and 8 MiB output cap. Native dev and release
  use no interpreter fuel. Retain containment and measure total memory
  and elapsed time across the process tree.

[Shopify](https://shopify.dev/docs/apps/build/functions/optimize-instruction-counts)
tracks instructions in tests and scales fuel for larger carts.
[AWS](https://docs.aws.amazon.com/lambda/latest/dg/configuration-timeout.html)
recommends testing timeout choices against realistic upper workloads.
[Cloudflare](https://developers.cloudflare.com/workers/platform/limits/)
separates CPU time from I/O waits. [Wasmtime](https://docs.wasmtime.dev/api/wasmtime/struct.Config.html#method.epoch_interruption)
distinguishes deterministic fuel from deadlines. Bound blocked host calls
separately. These are design examples only. [LOG-005](tasks/LOG-005.json)
qualification and stable profiles remain open.

### Escaped service names and interpreter work — 2026-12-17 (F131)

On Windows the bounded launcher now delivers all 23 distinct names below.
The interpreter reuses facts about the current value. The LOG parser counts
decoded bytes after validating the whole object. Neither change raises a limit.
Both orders of 4,096 ordinary names passed. With 4,096 maximally escaped
names the worker still exits 125 without output, now at the transition limit.

From the repository root after [private setup](#try-the-private-applications),
replay the 23-name case against an answer built from the decoded names.

```powershell
cargo build --offline --release --locked -j 2 -p anvl-host --example anvl-log-worker
if ($LASTEXITCODE -ne 0) { throw 'Worker build failed' }
@'
import hashlib, json, subprocess, sys
keys = ["\0" * 253 + "".join(chr(16 + int(c, 16)) for c in f"{n:03x}") for n in range(23)]
def encode(value):
    return (json.dumps(value, separators=(",", ":")) + "\n").encode()
data = b"".join(encode(dict(service=k, level="info", duration_ms=1)) for k in keys)
want = encode(dict(groups=[dict(service=k, count=1, duration_sum_ms=1, duration_max_ms=1) for k in keys]))
if len(data) != 36386 or hashlib.sha256(want).hexdigest() != "5f59668f50e74f6815f8b37b5a2dd6148a3511381eb8091e3ff43ef85f32aba3":
    raise SystemExit("Fixture mismatch")
p = subprocess.run([sys.executable, "-B", "experiments/log-cli-001/live-cli/anvl_log.py", "--", "-"],
                   input=data, capture_output=True, timeout=90)
if (p.returncode, p.stdout, p.stderr) != (0, want, b""):
    raise SystemExit(f"23 names failed with exit {p.returncode}, {len(p.stdout)} bytes, {p.stderr!r}")
print("23 names matched, 36836 bytes")
'@ | python -B -
if ($LASTEXITCODE -ne 0) { throw 'LOG replay failed' }
```

The isolated CSV admission and Linux observer experiments did not change
the defaults. One-byte CSV reads and reliable Linux peak reporting remain
open. See [the focused results](experiments/log-cli-001/results.json) under `LOG-004-current.integration_f131`.
The current sources still need Ubuntu verification and full qualification.

### Escaped LOG records and remaining limits — 2026-12-17 (F116)

On Windows the bounded worker now delivers the 256-row escaped-key report
that stopped at F52. It also handles 192 rows with an escaped initial and
12 rows sharing a fully escaped 256-byte name. Reverse and shuffled inputs
with 4,096 ordinary groups produced identical reports with fewer charged
elements. The 256-row control with a NUL in each service still stops before
output. Only development mode delivered that control.

From the repository root with the [private setup](#try-the-private-applications),
rebuild the embedded sources and use a fresh evidence directory.

```powershell
cargo build --offline --release --locked -j 2 -p anvl-host --example anvl-log-worker
$live = 'experiments/log-cli-001/live-cli'
python -B "$live/worker_tests.py" --worker target/release/examples/anvl-log-worker.exe `
  --evidence target/log-focused --case fixed-capacity-192-initial-escape `
  --case fixed-capacity-256-escaped-key --case bounded-exhaustion `
  --case launcher-budget --case launcher-development
```

The extreme LOG names and the earlier one-byte CSV reads need more admission
nodes than the profile allows. Linux still loses some peak receipts. Neither
supervisor change landed. For the 1,954-row CSV input, the interpreter outside
host callbacks took most of the measured time. Compilation dominated one row.
See [the measurements](experiments/log-cli-001/results.json) under `LOG-004-current.integration_f116`.
These focused checks leave acceptance open. No full gate ran on this snapshot.

### Private LOG and CSV delivery — 2026-12-17 (F52)

Both hosts passed the 48 LOG checks, including all six field orders at
192 rows and the 80-vector corpus. Windows passed 87 CSV checks. On Ubuntu
the supervisor sometimes returned 125 after the worker wrote the expected
bytes. Treat an incomplete receipt as failure. Neither trial hook replaced
the original.

Valid inputs can still exhaust the private profile. A 256-row escaped-key
LOG and a 4,096-group report with maximally escaped names stopped before
output. A CSV controller fed one byte at a time stopped after a correct
prefix. Next, measure cumulative admission and work alongside output size
and isolate the Linux stop-post timeout. A1, resource and workflow
qualification and the fresh aggregate remain open. See the
[replay](experiments/log-cli-001/plan.md#try-the-private-applications) and
[measurements](experiments/log-cli-001/results.json) under `LOG-004-current.integration_f52`.

### Windows assurance update — 2026-12-17 (F53)

The Windows aggregate pending at F52 passed on that snapshot before this
documentation update. The workspace had 1,593 passes and 87 ignored tests.
Both hosts passed the four original quickstart examples at F53. Ubuntu
coverage was focused. The later F56 replay with optimized Python passed
on Windows. On Ubuntu the revised check caught CSV exit 125 instead of 2
despite exact output and diagnostic bytes. It stopped before recovery.
The Linux supervisor failures, valid inputs that exhaust the profile and
pending quality checks still block qualification. See
[results](experiments/log-cli-001/results.json) under `LOG-004-current.integration_f53`.

## Task details

<details>
<summary>All task cards and dependency warnings</summary>

| Task | Status | Scope | Dependencies not recorded complete | Recorded quality |
| --- | --- | --- | --- | --- |
| [CONF-001](tasks/CONF-001.json) | complete | Separate normative conformance obligations from per-implementation coverage and provide an authority-pinned Stage-0 claim path. | none recorded | not recorded |
| [DELIVERY-001](tasks/DELIVERY-001.json) | complete | Enable honest planned-task records using the existing gates, reconcile current-stage audit findings and stale summaries, and bind every finding to a concrete delivery task or explicit later trigger without claiming implementation completion. | none recorded | not recorded |
| [DELIVERY-002](tasks/DELIVERY-002.json) | complete | Demonstrate a bounded telemetry-validation component written in ANVL source; connect the needed already-specified u8 comparisons and boolean short-circuit operations through checker-owned elaboration, reference execution, verified SSA and admitted Wasm. | none recorded | not recorded |
| [DELIVERY-003](tasks/DELIVERY-003.json) | complete | Resolve the known agent-workflow delivery gaps with diagnosed causes, deterministic end-to-end change/review demonstrations, minimal fixes and a separate fresh evaluation without altering the frozen M1E-004 results. | none recorded | not recorded |
| [DELIVERY-004](tasks/DELIVERY-004.json) | complete | Close the compiler-service recovery evidence gaps by mapping all nine stabilization properties to current code, exact tests, explicit non-applicability or bounded follow-up work, and distinguishing safe quarantine from useful recovery. | none recorded | not recorded |
| [DELIVERY-005](tasks/DELIVERY-005.json) | complete | Integrate the useful source component, secure change workflow and recovery evidence; measure their costs and close the delivery checkpoint with accurate capability and limitation reporting before broader M3 implementation. | none recorded | not recorded |
| [DIAG-001](tasks/DIAG-001.json) | complete | Assign stable diagnostics to the already-specified UTF-8 BOM rejection and bare-CR portability warning before implementing the source reader. | none recorded | not recorded |
| [LOG-001](tasks/LOG-001.json) | complete | Freeze the streaming log CLI contract, acceptance corpus, capability-gap map, research alternatives and approval boundaries. | none recorded | not recorded |
| [LOG-002](tasks/LOG-002.json) | in_progress | Connect accepted control flow and data operations needed by a source-written parsing kernel. | none recorded | [pending](evidence/quality/LOG-002.json) |
| [LOG-003](tasks/LOG-003.json) | in_progress | Implement ANVL-source JSON-line parsing, validation, filtering and bounded aggregation. | LOG-002 (in_progress) | [pending](evidence/quality/LOG-003.json) |
| [LOG-004](tasks/LOG-004.json) | in_progress | Deliver the log CLI with an approved minimal streaming host adapter and deterministic output. | LOG-003 (in_progress) | [pending](evidence/quality/LOG-004.json) |
| [LOG-005](tasks/LOG-005.json) | planned | Qualify useful source-written log analysis and publish reproducible results and native handoff. | LOG-004 (in_progress) | not recorded |
| [M0-000](tasks/M0-000.json) | complete | Create an honest v0.4.1 authority-bootstrap bundle from the available v0.4 guide without claiming the unavailable v0.4 hashes. | none recorded | not recorded |
| [M0-001](tasks/M0-001.json) | complete | Establish the governed repository foundation for ANSL development. | none recorded | not recorded |
| [M0-002](tasks/M0-002.json) | complete | Generate dependency-free Rust bindings for the v0.4.1 authority graph. | none recorded | not recorded |
| [M0-003](tasks/M0-003.json) | complete | Validate the task, evidence, target, profile, experiment, authority-context, and slice-completeness schemas as fail-closed authority records. | none recorded | not recorded |
| [M0-004](tasks/M0-004.json) | complete | Generate a rule-to-obligation coverage report and fail the aggregate CI gate on orphaned or stale normative assets. | none recorded | not recorded |
| [M0-005](tasks/M0-005.json) | complete | Create a deterministic command runner with a versioned, fail-closed JSON result envelope. | none recorded | not recorded |
| [M0-006](tasks/M0-006.json) | complete | Establish a separately executable independent-semantics track, frozen seed evaluator, and provenance/overlap dossier before static semantics expand. | none recorded | not recorded |
| [M1-CLOSE-001](tasks/M1-CLOSE-001.json) | complete | Reconcile and close every M1A through M1E rule obligation before M2 activation, repair the milestone gate, resolve implementation and conformance gaps in dependency order, and leave an immutable evidence-bound pre-M2 closure record. | none recorded | not recorded |
| [M1A-001](tasks/M1A-001.json) | complete | Implement the Stage-0 Rust UTF-8 byte source model, deterministic source coordinates, and source-encoding diagnostics with executable conformance claims. | none recorded | not recorded |
| [M1A-002](tasks/M1A-002.json) | complete | Freeze and implement the Stage-0 Rust lossless lexer with Unicode 17 identifiers, nested and documentation comments, trivia, longest-match tokens, normalized literals, stable recovery diagnostics, and bounded deterministic behavior. | none recorded | not recorded |
| [M1A-003](tasks/M1A-003.json) | complete | Freeze and implement the safe Stage-0 immutable full-fidelity green tree, navigable red wrappers, checked builder, opaque allocation identity, and observable path-copy reuse required by the future parser. | none recorded | not recorded |
| [M1A-003R](tasks/M1A-003R.json) | complete | Close the M1A-003 review by making tree conformance inputs implementation-neutral and adding a deterministic freshness gate for derived repository status. | none recorded | not recorded |
| [M1A-004](tasks/M1A-004.json) | complete | Implement the complete Core-0 EBNF as a dependency-free full-fidelity precedence parser with deterministic bounded recovery. | none recorded | not recorded |
| [M1A-005](tasks/M1A-005.json) | complete | Complete the M1A syntax milestone with a dependency-free canonical formatter, syntax round-trip and idempotence properties, and reuse-aware single-edit incremental reparse equivalent to a clean parse. | none recorded | not recorded |
| [M1B-001](tasks/M1B-001.json) | complete | Implement a hermetic bounded module graph with deterministic explicit-import, visibility, re-export, symbol-ID, and scoped Unicode-security behavior. | none recorded | not recorded |
| [M1B-001A](tasks/M1B-001A.json) | complete | Apply the approved package-instance and package-local module tuple correction to the M1B-001 resolver without prematurely adding package-alias syntax. | none recorded | not recorded |
| [M1B-002](tasks/M1B-002.json) | complete | Implement the owner-approved bounded bidirectional Core-0 checked-type boundary with canonical identity, local generic inference, causal diagnostics, typed-hole obligations, recursive-storage validation, and deterministic resource limits. | none recorded | not recorded |
| [M1B-002A](tasks/M1B-002A.json) | complete | Research, pre-register, execute, and validate the owner-gated comparison of shared obligation representations and semantic identity/evolution models before M1B-002 or M1C fixes public identity. | none recorded | not recorded |
| [M1B-003](tasks/M1B-003.json) | complete | Implement exact Core-0 unary and binary operator typing from the normative generated registry, including contextual literals, structural equality eligibility, stable diagnostic precedence, and downstream evaluation/failure metadata. | none recorded | not recorded |
| [M1B-004](tasks/M1B-004.json) | complete | Implement the owner-approved finite Core-0 constant engine over checked types and generated authority, including target-aware values, deterministic cross-module dependencies and cycles, checked failures, poison suppression, and explicit resource limits. | none recorded | not recorded |
| [M1B-005](tasks/M1B-005.json) | complete | Implement the owner-approved bounded Core-0 typed-pattern, qualified-constructor, usefulness, and exhaustive-match phase over canonical checked types and closed variants, with stable diagnostics, witnesses, poison suppression, and deterministic resource limits. | none recorded | not recorded |
| [M1B-005A](tasks/M1B-005A.json) | complete | Compare safe ownership, mutable-value, region, reference-counting, managed-graph, restricted-borrowing, and explicit hybrid memory/access architectures under one frozen cross-profile protocol, then obtain repository-owner approval for the Pareto frontier and the implementation seams M1B-006 and M1B-007 may rely on. | none recorded | not recorded |
| [M1B-006](tasks/M1B-006.json) | complete | Select, obtain owner approval for, and implement the smallest private Core-0 affine move and definite-initialization analysis that preserves explicit take, exact Copy derivation, whole-place moves, conservative control-flow joins, deterministic drop facts, stable causal diagnostics, and bounded checking. | none recorded | not recorded |
| [M1B-007](tasks/M1B-007.json) | complete | Select, obtain owner approval for, and implement the smallest private Core-0 nonescaping read/inout access analysis that enforces projection-aware exclusivity, exact call and match-arm lifetimes, deterministic evaluation, stable diagnostics, and bounded checking without introducing reference values or public lifetime state. | none recorded | not recorded |
| [M1B-008](tasks/M1B-008.json) | complete | Select, obtain owner approval for, and implement the smallest bounded Core-0 effect, contract, and allocation-resource analysis that infers exact closed effects, validates executable contracts, preserves explicit failure/resource boundaries, and materializes stable private facts for M1C without introducing open effect rows, handlers, or public runtime formats. | none recorded | not recorded |
| [M1C-001](tasks/M1C-001.json) | complete | Select, obtain owner approval for, and implement the smallest bounded typed semantic graph that materializes complete checked Core-0 semantics, publishes transport-independent exact identities and importer-facing interface fingerprints, retains explanatory provenance, and exposes deterministic bounded agent projections without freezing compiler-private caches or future protocol formats. | none recorded | not recorded |
| [M1C-002](tasks/M1C-002.json) | complete | Implement the owner-approved complete executable typed-semantic-graph projection and an independent safe-Rust iterative Core-0 reference interpreter with exact runtime values, panic cleanup, allocator and host transcripts, deterministic dimensional limits, portable floating-point observations, and fail-closed outcomes. | none recorded | not recorded |
| [M1C-003](tasks/M1C-003.json) | complete | Implement and honestly measure the owner-approved bounded verified-change CLI vertical: immutable propose, validate, approve, create-only apply, and replay stages; typed transitive capability requirements; a fail-closed pure Core-0 source-to-reference-execution slice; and identical text-patch and semantic-capsule workflows over twelve frozen tasks. | none recorded | not recorded |
| [M1D-001](tasks/M1D-001.json) | complete | Research, owner-approve, specify, and implement a bounded typed Core SSA representation, TSG-to-SSA construction boundary, and fail-closed verifier that preserves Core-0 source authority, explicit effects and resource operations, ownership and drop obligations, panic edges, provenance, determinism, security, and future backend independence. | none recorded | not recorded |
| [M1D-002](tasks/M1D-002.json) | complete | Research, owner-approve, specify, implement, and reproduce a closed executable Core SSA 0.2 program, separate direct iterative SSA interpreter, and semantic-path differential corpus that preserve the complete Core-0 source observation without sharing executable semantics with the primary interpreter. | none recorded | not recorded |
| [M1E-001](tasks/M1E-001.json) | complete | Research, owner-approve, specify, implement, and reproduce a bounded transport-neutral diagnostic report with honest scoped completeness, causal ordering and suppression, typed data-minimized facts, exact verified repair applicability, and pure one-way LSP 3.18 and SARIF 2.1.0 projections. | none recorded | not recorded |
| [M1E-002](tasks/M1E-002.json) | complete | Research, owner-approve, specify, implement, and reproduce a bounded self-describing transport-neutral ANVL compiler-service kernel with a conforming LSP 3.18 stdio facade, exact authority-pinned initialization and document snapshots, strict method availability, analysis-only incomplete programs, public immutable transaction and capability-lineage types, and no M1E-003 application authority. | none recorded | not recorded |
| [M1E-003](tasks/M1E-003.json) | complete | Research, owner-approve, specify, implement, and reproduce bounded semantic slicing, obligation explanation, typed-hole completion, exact semantic-transaction validation, transitive capability-delta reporting, independently authorized atomic in-memory patch application, rollback evidence, and model-independent replay over the M1E-002 compiler-service boundary. | none recorded | not recorded |
| [M1E-004](tasks/M1E-004.json) | complete | Preregister, owner-approve, execute, reproduce, and publish the first 100-task causal ANVL-internal benchmark comparing identical source-only agent workflows with bounded semantic slices, explanations, typed-hole candidates, and verified semantic transactions. | none recorded | not recorded |
| [M1F-001](tasks/M1F-001.json) | complete | Implement, compare, measure, reproduce, and internally accept the owner-approved dependency-free Python M1F-0.1 abstract machine against the existing Rust source and SSA interpreters, evaluate the frozen certificate hypotheses without widening the evidence claim, and preserve the external review packet for RELEASE-001. | none recorded | not recorded |
| [M1F-001R](tasks/M1F-001R.json) | complete | Audit and preregister M1F-001; research and experimentally compare independent executable, semantics-DSL, mechanized, hybrid, and certificate approaches; and present a bounded evidence-backed production proposal for owner decision without changing language or compiler behavior. | none recorded | not recorded |
| [M1F-002](tasks/M1F-002.json) | complete | Implement and reproduce the owner-approved bounded Lean 4 assurance bridge for seven high-risk M1F obligations, with fail-first tests, exact correspondence checks, theorem-killing mutations, explicit trusted-base limits, and no substitution for independent review. | none recorded | not recorded |
| [M1F-002R](tasks/M1F-002R.json) | complete | Audit the completed agent-executable M1F evidence, research assurance resources not covered by the original M1F survey, compare bounded mechanization and verification bridges, run a dependency-free feasibility probe, and preregister a smallest-credible proposal without claiming independent review or installing a new toolchain. | none recorded | not recorded |
| [M1F-003](tasks/M1F-003.json) | complete | Establish a bounded local source-to-outcome vertical-assurance gate over the existing u8 arithmetic execution slice, using real ANVL source, the production front end, source and checked-SSA execution, an independent Python oracle, semantic-coverage-driven source variants, fail-first TDD, and two-host reproduction without widening the language or M1F claims. | none recorded | not recorded |
| [M1F-004](tasks/M1F-004.json) | complete | Implement Decision 0038's bounded checked-source elaboration stage using compact checker-owned facts, structural binder identity, validated executable TSG output, fail-first TDD, independent expectations, mutation controls, and locked/offline two-host reproduction. | none recorded | not recorded |
| [M1F-004R](tasks/M1F-004R.json) | complete | Audit the checked-source-to-executable-TSG gap, research staged lowering architectures broadly from primary and official sources, compare plausible ANVL placements with a frozen dependency-free probe, and preregister the smallest useful locals/control-flow/calls source slice for a later owner-approved implementation without changing compiler behavior or activating M2. | none recorded | not recorded |
| [M2-001](tasks/M2-001.json) | complete | Implement Decision 0040's first versioned target/profile and artifact-metadata slice with fail-first tests, exact input bindings, bounded strict parsing, focused primary-source research, and honest separation of metadata validity from execution authority. | none recorded | not recorded |
| [M2-002](tasks/M2-002.json) | complete | Implement a target-aware checked-source pipeline and the smallest independently validated deterministic Core Wasm emitter from verified SSA, preserving checked arithmetic and complete value/PanicInfo observations through a compiler-private experimental observation encoding. | none recorded | not recorded |
| [M2-003](tasks/M2-003.json) | complete | Harden the first verified-SSA Core Wasm slice with bounded independent validation, exact empty import closure, deterministic hostile-input and semantic differential campaigns, and permanent minimized regressions. | none recorded | not recorded |
| [M2-004](tasks/M2-004.json) | complete | After owner approval of the bounded Component contract, implement a separately pinned WIT/Canonical-ABI projection around the same verified-SSA/Core-Wasm semantic emitter, preserving complete supported outcomes, checked scalar inout and actual ordered host effects. | none recorded | not recorded |
| [M2-005](tasks/M2-005.json) | complete | Implement the owner-approved capability-sealed restricted Core-Wasm host with independent admission, exact grants and revocation, two independently implemented engines, fresh workers, native Windows and Ubuntu containment, bounded resources, stable failure classes, and replayable security/supply-chain evidence. | none recorded | not recorded |
| [M2-006](tasks/M2-006.json) | complete | After exact owner approval, establish the bounded M2 portable backend on a separate provider-operated native ARM64 Linux host using a private GitHub Actions two-builder/two-host crossing matrix, durable hash-bound evidence, honest containment decomposition, and no bare-metal performance overclaim. | none recorded | not recorded |
| [M2-GATE](tasks/M2-GATE.json) | complete | Select the smallest secure and reversible M2 portable-backend architecture through current primary-source research, a frozen competing-design comparison, and executable Core WebAssembly, Component, constrained-runtime, capability, resource, portability, and supply-chain probes before any production backend is implemented. | none recorded | not recorded |
| [M3-001](tasks/M3-001.json) | in_progress | Admit checked native inputs and qualify a closed x86-64 Linux target/tool/private-ABI boundary for the bounded log-delivery native path. | none recorded | [pending](evidence/quality/M3-001.json) |
| [M3-GATE](tasks/M3-GATE.json) | complete | Qualify a reversible native-backend architecture after current dependency requalification, using primary-source research, a frozen comparison and test-first semantic, security, resource, tooling and portability probes before owner promotion. | none recorded | not recorded |
| [NAME-001](tasks/NAME-001.json) | complete | Adopt ANVL, the AI-Native Versatile Language, as the project identity before public release. | none recorded | not recorded |
| [PROCESS-001](tasks/PROCESS-001.json) | complete | Require every new task to use recorded red-green TDD for observable behavior changes or declared validation-first evidence for non-behavioral work. | none recorded | not recorded |
| [PROCESS-002](tasks/PROCESS-002.json) | complete | Record risk-triggered verification gates and define ANVL artifact, interface, transport, cross-build, and publication contracts. | none recorded | not recorded |
| [PROCESS-003](tasks/PROCESS-003.json) | complete | Establish a lifecycle-wide optional agent plane with deterministic validation, security and supply-chain boundaries, and whole-system efficiency evidence. | none recorded | not recorded |
| [PROCESS-004](tasks/PROCESS-004.json) | complete | Adopt a milestone-gated proof-application portfolio with fair comparison, whole-system evidence, and governed issue classification. | none recorded | not recorded |
| [PROCESS-005](tasks/PROCESS-005.json) | complete | Compare established module, package, and hermetic build-system designs and recommend a migration-safe long-term architecture for ANVL. | none recorded | not recorded |
| [PROCESS-006](tasks/PROCESS-006.json) | complete | Audit ANVL design-decision coverage, research material gaps, and establish a risk-tiered machine-checked trigger ledger before M1B-002. | none recorded | not recorded |
| [PROCESS-007](tasks/PROCESS-007.json) | complete | Research and experimentally compare the M1B-002 type-representation and checking strategies deeply enough to make an owner-gated implementation decision. | none recorded | not recorded |
| [PROCESS-008](tasks/PROCESS-008.json) | complete | Complete the project-wide course correction by repairing authority claims, formalizing the verified-semantic-transaction and obligation boundary, moving innovation gates before dependent architecture freezes, and defining the first measurable adoption proof without rewriting sound foundations. | none recorded | not recorded |
| [PROCESS-009](tasks/PROCESS-009.json) | complete | Make agent capability boundaries explicit and fail closed when a task depends on repository-owner authority, genuinely independent review, real users, physical hardware, legal or certification judgment, or external accounts and credentials. | none recorded | not recorded |
| [PROCESS-010](tasks/PROCESS-010.json) | complete | Make current language and toolchain leaders an explicit moving adoption floor while requiring ANVL to test measurable beyond-baseline and first-principles advances before public positioning. | none recorded | not recorded |
| [PROCESS-011](tasks/PROCESS-011.json) | complete | Establish a dated, source-backed survey of how mainstream and AI-forward language ecosystems positioned and delivered AI-assisted development from 2025-01-01 through 2026-08-18, then assign each material competitive gap to an ANVL milestone. | none recorded | not recorded |
| [PROCESS-012](tasks/PROCESS-012.json) | complete | Adopt authority-bounded self-stabilization where ANVL state can safely converge, audit older computing concepts for evidence-backed modern value, assign every selected concept to an executable milestone, and reject concepts whose original assumptions conflict with ANVL authority, safety, or simplicity. | none recorded | not recorded |
| [PROCESS-013](tasks/PROCESS-013.json) | complete | Search broadly across historically constrained or underused ideas in programming languages, compilers, verification, interaction, concurrency, runtimes, operating systems, databases, AI, and software evolution; record what changed; and convert only the strongest combinations into owned, falsifiable ANVL experiments. | none recorded | not recorded |
| [PROCESS-014](tasks/PROCESS-014.json) | complete | Create one readable, non-authoritative design handbook linking current accepted choices, implementation evidence, reasoning, limitations and revisit triggers; enforce reference and review freshness through the existing repository gate. | none recorded | not recorded |
| [PROCESS-015](tasks/PROCESS-015.json) | in_progress | Make the existing indexed-write allocation qualification a live aggregate gate, require per-slice quality review, and audit process enforcement gaps without claiming unimplemented automation. | none recorded | [pending](evidence/quality/PROCESS-015.json) |
| [PROCESS-016](tasks/PROCESS-016.json) | in_progress | Close the process-audit gaps and qualify high-risk existing feature slices through evidence reconciliation, test-first enforcement and measured improvements before further feature expansion. | none recorded | [pending](evidence/quality/PROCESS-016.json) |
| [PROCESS-017](tasks/PROCESS-017.json) | in_progress | Audit self-confirming and vacuous test patterns, strengthen confirmed weak checks, and require oracle/fault-sensitivity evidence at future slice qualification. | none recorded | [pending](evidence/quality/PROCESS-017.json) |
| [PROCESS-018](tasks/PROCESS-018.json) | in_progress | Make the concurrency and soundness comparison actionable, audit planned language capabilities and cross-cutting designs, consolidate document navigation and reusable pressure-test/compiler-testing/migration processes, carry forward source-backed migration lessons and language-selection capability requirements at named consumer gates, and perform the owner-requested line-by-line documentation review with explicit coverage and unresolved findings. Finish audit dispositions, detect unlinked Markdown drift, and generate one cascading progress dashboard from existing task, quality, feature and application owners. | none recorded | [pending](evidence/quality/PROCESS-018.json) |
| [RELEASE-001](tasks/RELEASE-001.json) | in_progress | Obtain a genuine independent technical review of the fixed release candidate and M1F semantic-assurance packet before ANVL's first public release or any independent-review or independent-reproduction claim. | M7-GATE (no task card); ADOPT0 (no task card) | [pending](evidence/quality/RELEASE-001.json) |
| [SRC-COORD-001](tasks/SRC-COORD-001.json) | complete | Define deterministic source coordinates and bind every source-level lexical policy to its stable diagnostic before implementing the source reader. | none recorded | not recorded |
| [UPGRADE-001](tasks/UPGRADE-001.json) | complete | Requalify the dependency integration at 5f676832363f674f7521ef8674cf125d3634f9a8 before starting M3-GATE, preserving completed M2 evidence at its original immutable revisions. | none recorded | not recorded |
| [UPGRADE-002](tasks/UPGRADE-002.json) | complete | Update the exact Rust pin from 1.96.0 to 1.99.0 and the Wasmtime Cargo dependency from 48.0.1 to =48.0.5 as one owner-requested maintenance change, preserving the baseline scoreboard. | none recorded | [qualified](evidence/quality/UPGRADE-002.json) |

</details>

<details>
<summary>Recorded quality reasons (not a fresh qualification run)</summary>

### LOG-002 — pending

[evidence/quality/LOG-002.json](evidence/quality/LOG-002.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/LOG-002.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### LOG-003 — pending

[evidence/quality/LOG-003.json](evidence/quality/LOG-003.json)

Framing successor retains its dated scoped27checks/188pairs/10intended assertion kills per host and75 receipts. LOG004 startup-successor now qualifies ANVL-owned workspace storage under explicit diagnostic allowances, not the live driver. Complete stream integration, actual commands/whole-stream physical resources and broad A1/P03/current-tree qualification remain incomplete. Existing defaults/accounting are unchanged; historical broad receipts are not relabeled current.

### LOG-004 — pending

[evidence/quality/LOG-004.json](evidence/quality/LOG-004.json)

Private Linux and Windows file/pipe launchers have scoped evidence. Query/profiling, three-workload capacity and bounded performance approvals are resolved at their recorded scopes. Original-limit full acceptance is still unqualified; temporary-profile7/16/full-line success and retained runtime physical-copy savings do not change logical work or permanently adopt a profile. Larger-stream/cross-host qualification, applicable exclusions, measured stable profile, build-from-empty and current A1/P03/full LOG005 gates remain. No completion inferred from component counts.

### M3-001 — pending

[evidence/quality/M3-001.json](evidence/quality/M3-001.json)

Repository assessment remains active, not native/LOG005 completion. Retain dated part30 copy/aggregate-read evidence, part31's real missing-memset failure, part32's qualified private fill leaf and the recorded part33 private-call/copyback/SDK follow-through in experiments/log-cli-001/plan.md. These are bounded Linux experimental contracts, not a production backend, native Windows or the actual nine-argument log application's ABI/host qualification. Current-input reconciliation, physical peak/stack/accounting, artifact/reproducibility/containment and original LOG005 gates remain open. Historical failures and outcomes are unchanged; no current whole-tree pass or support expansion is inferred.

### PROCESS-015 — pending

[evidence/quality/PROCESS-015.json](evidence/quality/PROCESS-015.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/PROCESS-015.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### PROCESS-016 — pending

[evidence/quality/PROCESS-016.json](evidence/quality/PROCESS-016.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/PROCESS-016.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### PROCESS-017 — pending

[evidence/quality/PROCESS-017.json](evidence/quality/PROCESS-017.json)

2026-09-26 Rust-suite follow-through passes on Windows and Ubuntu (595 passed, 10 ignored each), with 14 detected/restored Windows fault controls and clean formatting/Clippy. Full aggregate exits 1 at the previously known core-SSA hash mismatch for crates/anvl-ssa/src/lib.rs, before later stages. M1F exact test-line evidence is also stale but remains within its budget; earlier P03 qualification remains open. No frozen pins were refreshed. See experiments/process-017/follow-through.md; earlier audit evidence remains historical.

### PROCESS-018 — pending

[evidence/quality/PROCESS-018.json](evidence/quality/PROCESS-018.json)

2026-09-26: Approved Decision 0048 is implemented in authority 0.3.3, typing/constants/effect facts, existing source lowering and both typed execution engines. Final Windows workspace: 593 passed, 10 ignored; focused Ubuntu: 22 passed, 2 ignored; clippy, bindings, schemas and 47 type-conformance cases pass. Full scripts/check.ps1 exits 1 at core-ssa-001: the recorded production hash for crates/anvl-ssa/src/lib.rs is stale. Historical receipts and authority pins are preserved, not silently rebound. Current-input experiment/conformance qualification, unit/indexed-inout source gaps, LR12/LR17/presentation repairs, LR19 before reuse and P03 remain open. Bounded implementation is not full PROCESS-018 completion, wider backend support, performance qualification or certification. No commit or push. See shift-implementation.md and shift-validation.txt under experiments/process-018.

### RELEASE-001 — pending

[evidence/quality/RELEASE-001.json](evidence/quality/RELEASE-001.json)

Genuine independent pre-release review remains outstanding.

### UPGRADE-002 — qualified

[evidence/quality/UPGRADE-002.json](evidence/quality/UPGRADE-002.json)

No summary reason recorded; inspect the receipt for evidence and limits.

</details>

## Language features

Owner: [feature inventory](research/language-feature-inventory-2026.md#normalized-feature-coverage). Bounded support is not universal support; proposed probes are not executed tests.

Each question counts once. Questions without an individual claim count as `unselected` and `unassessed`. Only `retain` marks a selected mechanism. A `bounded` entry cites an implementation and a test for the stated scope.

| Intent | bounded | specified | deferred | unassessed | excluded | Total |
| --- | --- | --- | --- | --- | --- | --- |
| retain | 72 | 13 | 0 | 0 | 0 | 85 |
| candidate | 7 | 0 | 0 | 40 | 0 | 47 |
| deferred | 0 | 1 | 28 | 0 | 0 | 29 |
| unselected | 12 | 6 | 23 | 159 | 2 | 202 |
| exclude | 0 | 0 | 0 | 0 | 2 | 2 |
| Total | 91 | 20 | 51 | 199 | 4 | 365 |

<details>
<summary>Retained questions without bounded evidence (13)</summary>

| Subfeature | Current evidence | Remaining work |
| --- | --- | --- |
| [F01.definite_initialization](research/language-matrix/detail-features/f01.md#f01definite_initialization) Definite initialization | specified | Keep branch/loop and source-execution evidence distinct when qualifying additional forms. |
| [F10.field_visibility](research/language-matrix/detail-features/f10.md#f10field_visibility) Field visibility | specified | Test an external client with successful permitted access and exact private read and construction failures. |
| [F16.nominal_typing](research/language-matrix/detail-features/f16.md#f16nominal_typing) Nominal type identity | specified | B4/B9: preserve wrong-identity/shape controls and qualify a usable external client before claiming independent public nominal interfaces or stable ABI. |
| [F18.modules](research/language-matrix/detail-features/f18.md#f18modules) Modules and imports | specified | B9: qualify a usable multi-module source library/client, then dependency errors and exact provider identity; retain hermetic explicit graph inputs. |
| [F18.visibility](research/language-matrix/detail-features/f18.md#f18visibility) Module visibility | specified | Pair successful external client execution with exact private-item and private-field failures. |
| [F18.namespaces](research/language-matrix/detail-features/f18.md#f18namespaces) Namespaces and qualified names | specified | B9: preserve name-collision and source-order controls; compare same path under distinct package instances before any package/interface evolution. |
| [F19.shared_borrow](research/language-matrix/detail-features/f19.md#f19shared_borrow) Shared read borrows | specified | At B5 qualify source/backend call-duration behavior and retained-view pressure; first-class borrowing remains separately gated. |
| [F19.exclusive_borrow](research/language-matrix/detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | specified | Keep disjoint positive and overlapping negative witnesses together when extending place normalization or introducing foreign aliases. |
| [F19.alias_control](research/language-matrix/detail-features/f19.md#f19alias_control) Alias restrictions | specified | Exercise valid disjoint operations as well as rejects; B5/B7 must separately qualify heap identity, foreign aliases and concurrency. |
| [F23.panic_abort](research/language-matrix/detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | specified | Retain distinct outcomes and committed-effect prefixes when extending source/backends; no catch or abort-cleanup inference. |
| [F24.purity](research/language-matrix/detail-features/f24.md#f24purity) Checked purity | specified | Test new prelude/FFI declarations and imported summaries against their actual effects; retain trust and leakage limits. |
| [F29.typed_holes](research/language-matrix/detail-features/f29.md#f29typed_holes) Typed incomplete programs | specified | Retain invalid-source/analysis/build distinctions and fresh approval checks; separately qualify every candidate completion through source execution. |
| [F34.ai_task_evaluation](research/language-matrix/detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | specified | Run a newly authorized controlled task study with current inputs, independent expected outcomes, total cost and honest adoption measurement. |

</details>
<!-- anvl-details.json 0739F34579072B28B03DDCA4F7A9303057A04193D4B99CE65651106BE09AD406 -->
<!-- subfeatures.json 2B4EAA039C339C68BAFF267EAE0355D3E64FFEFF499B83B96EE1E43D35BDF934 -->

[All individual claims, their scope and sources](research/language-matrix/detail-profiles/anvl.md)

### Feature families

- **B — bounded executable evidence:** a named source workload works on its tested
  path. This does not generalize to every type, combination or backend.
- **L — specified/layered:** present in the accepted core or individual compiler
  layers, but broad source-to-execution coverage is not established here.
- **D — deferred direction:** explicitly outside the current core or deferred by
  existing design records. This is not permanent rejection.
- **U — unassessed:** this survey does not establish an accepted, complete ANVL
  solution. It is not proof that no relevant code exists anywhere in the repository.

Mixed entries separate an existing foundation from a missing broader capability.
Do not turn these labels into a readiness percentage.

Evidence keys used below:

- **G:** [normative graph](spec/spec-graph.json),
  [grammar](spec/grammar/core0.ebnf) and the historical
  [guide](anvl_unified_development_guide_v0_4.md), read with accepted patches.
- **E:** [current source elaborator](crates/anvl-elaborate/src/lib.rs),
  [while witnesses](crates/anvl-elaborate/tests/source_while.rs),
  [array witnesses](crates/anvl-elaborate/tests/source_arrays.rs), and
  [record/text witnesses](crates/anvl-elaborate/tests/source_records_text.rs).
  Bounded while, fixed Copy-array and non-generic record/text paths now execute
  through reference/SSA. This corrects the original survey's stale exclusions;
  it does not establish general loop/match/generic/callable support or backend
  parity. Grammar and hand-built IR acceptance are not source execution evidence.
  At a7f55af on the feat/enums branch (since merged to main), E also includes
  [control](crates/anvl-elaborate/tests/source_control.rs),
  [signed](crates/anvl-elaborate/tests/source_signed.rs),
  [field/bitwise](crates/anvl-elaborate/tests/source_fields.rs),
  [tuple/char](crates/anvl-elaborate/tests/source_tuples.rs),
  [enum/Option/Result](crates/anvl-elaborate/tests/source_variants.rs),
  [propagation](crates/anvl-elaborate/tests/source_propagation.rs) and
  [text query](crates/anvl-elaborate/tests/source_text_queries.rs) witnesses.
  Generic functions/records, guards, let destructuring, affine aggregates,
  floats and backend parity were outside that snapshot.
  The [basics audit](experiments/process-018/anvl-basics-audit-002.json) and
  [text and numeric audit](experiments/process-018/anvl-text-numeric-audit-004.json)
  also describe earlier revisions. The family rows below include later source
  examples and tests inspected at 3849dec. Each link identifies the scope of
  the evidence. A test's presence does not certify a fresh run on this host.
- **V:** [telemetry source workload](examples/telemetry-validation/README.md),
  [delivery results](experiments/delivery-vertical-001/results.json) and
  [host execution tests](crates/anvl-host/tests/delivery_vertical.rs).
- **T:** [type-checker evidence](experiments/type-checker-001/results.json),
  [module evidence](experiments/module-system-001/results.json) and
  [pattern research](experiments/pattern-usefulness-001/research.json).
- **M:** [memory alternatives](experiments/memory-model-001/results.json),
  [affine flow](experiments/affine-flow-001/README.md) and
  [access model](experiments/access-model-001/README.md).
- **R:** [effects/contracts/resources](experiments/effect-contract-resource-001/results.json).
- **H:** [handbook dimensions and open questions](DESIGN.md), including backend,
  tooling, recovery, interoperability and release boundaries.

34 tracked capability rows. Prospective ideas and shared experiments remain in the [comparison register](research/feature-comparison-and-prospects-2026.md) and [design audit](research/feature-design-evidence-audit-2026.md).

| ID | Programmer capability; useful comparators | ANVL status and evidence | Smallest useful coverage probe |
| --- | --- | --- | --- |
| F01 | Bindings, arithmetic, conditions, direct functions; all surveyed families | B for signed and unsigned arithmetic, bitwise operators, early return, recursion, [lazy else-if chains](crates/anvl-elaborate/tests/source_patterns.rs), [float operations](crates/anvl-elaborate/tests/source_numbers.rs) and [functions with contracts](crates/anvl-elaborate/tests/source_contracts.rs) on the tested interpreter paths. L for other operator and type combinations (G, E, V). | Combine overflow and contract failures in successive conditions and check which one runs first. |
| F02 | Repetition, early exit, iteration; Rust, C, Python, Go | B for source while, nesting, mutation and zero iterations on reference/SSA; at a7f55af (feat/enums, merged) also loop, break, continue and loop break values. D for labelled exits; U for general iterator/for forms (G, E). | Extend the bounded scan with every claimed early-exit form and ownership/failure interactions. |
| F03 | Records, variants, tuples, destructuring and exhaustive matching; Rust, OCaml, Haskell, Scala | B for tuples, records, enum/Option/Result construction and exhaustive matching, including [generic record patterns](crates/anvl-elaborate/tests/source_patterns.rs), [guards over owned payloads](crates/anvl-elaborate/tests/source_guards.rs), [public records and enums](crates/anvl-elaborate/tests/source_public_nominals.rs) and a [recursive boxed tree](examples/basics/programs/10_binary_tree.anvl). L for destructuring in `let` bindings (G, T, E). | Compare nested record and tuple bindings in a match and a let, including an attempted second move. |
| F04 | Fixed arrays, slices, growable sequences, maps and sets; C, Zig, Python, JavaScript | B for fixed Copy arrays with indexed reads and writes (E). The provisional `--std` library supplies a growable [Vec](library/vec.anvl) and ordered [Map](library/map.anvl) used by the [word counter](examples/word_frequency.anvl). [CLI tests](crates/anvl-elaborate/tests/programs.rs) cover ordering and Unicode. Lookups require a copy function. U for a general slice or set API. | Check allocation limits and retained storage after repeated insertion, replacement and removal of owned values. |
| F05 | Text, bytes, Unicode, formatting, regex and binary packing; Perl, Python, PHP | B for decoded text, moves, equality, concatenation, Unicode character patterns and byte/scalar queries (E). The provisional [StringBuilder](library/string_builder.anvl) appends text, characters, booleans and selected integers with [UTF-8 and boundary tests](crates/anvl-elaborate/tests/programs.rs). U for a general processing library including regex and binary packing. | Round-trip binary input through a UTF-8 log parser and distinguish malformed encodings from size limits. |
| F06 | Numeric range/precision, decimal/big integers, vectors; C, C++, JavaScript, Python | B for checked signed and unsigned arithmetic through 128-bit examples, truncating integer division, bounded shifts, [f32/f64 literals and arithmetic](crates/anvl-elaborate/tests/source_numbers.rs) and [explicit numeric conversions](crates/anvl-elaborate/tests/source_conversions.rs). [Negative probes](examples/basics/conversions/expected.json) cover implicit widening and `as` casts. U for decimal, arbitrary precision and vector libraries. | Money arithmetic and wide-integer round-trip with explicit rounding/overflow. |
| F07 | First-class functions, closures/captures, higher-order APIs; Rust, JavaScript, Ruby, Haskell | B for [named function values](crates/anvl-elaborate/tests/source_functions.rs) passed, stored, returned and called indirectly with checked parameter modes and effects. The [map library](library/map.anvl) takes comparison and copy callbacks. U for closures that capture local state. | Capturing callback used by a collection operation; escaping/lifetime negatives. |
| F08 | Generators, lazy sequences and comprehensions; Python, JavaScript, Haskell | B for bounded [LOG stream replay](crates/anvl-elaborate/tests/log_stream_execution.rs) and named [collection callbacks](library/map.anvl). U for general lazy sequences, generators, iterator cleanup and fusion (G, E, H). | Streaming transform of input larger than available memory with early termination. |
| F09 | Named/default/variadic arguments and ergonomic API calls; Python, Kotlin, Ruby | U for these conveniences; core direct calls are not equivalent coverage (G, E). | Configurable API with defaults; compare source size, ambiguity and diagnostics. |
| F10 | Encapsulation, construction and composition; C#, Java, Swift, Ruby | B for record construction, field assignment, Copy-value independence and record/array composition (E). [Public interface tests](crates/anvl-elaborate/tests/source_public_nominals.rs) cover public records and enums with Copy and affine fields, including field order and variant payloads. U for an opaque cross-module API or complete object model (G, T). | Stateful component with private invariants and a public operation API. |
| F11 | Methods, properties and extensions; C#, Swift, Kotlin, Scala | U beyond record-field syntax and free functions (G). | Extensible domain API; compare free functions, methods and extension resolution. |
| F12 | Interfaces, traits, protocols and constrained polymorphism; Rust, C#, Swift, Go, Haskell | B for [explicit generic definitions](examples/basics/programs/11_generic_helpers.anvl) without trait bounds. D for traits (G, T, H). | Two storage implementations consumed by one generic client. |
| F13 | Runtime polymorphism, plugins and heterogeneous collections; Java, C++, TypeScript, Elixir | D for dynamic dispatch; U for a complete plugin/object protocol (G, H). | Runtime-selected provider with an explicit allocation and failure contract. |
| F14 | Class inheritance, overriding, mixins and delegation; C++, C#, Ruby, PHP | U: no class/inheritance production in the current grammar (G). | Port a small hierarchy; compare inheritance, delegation and composition fairly. |
| F15 | Generic reuse, inference and specialization; Rust, Java, OCaml, Zig | B for local inference, generic enums including Option/Result, [generic records and functions](examples/basics/programs/11_generic_helpers.anvl), and [monomorphic copies](crates/anvl-elaborate/tests/source_functions.rs) for inferred argument types, recursive calls and function values. Specialization has per-definition limits. Core-0 excludes implicit generalization and trait constraints (G, T, E). | Combine generic recursion with an owned record and verify diagnostics at the specialization limit. |
| F16 | Structural/union typing, narrowing and nullable values; TypeScript, Kotlin, Scala | B for matching Option values with Copy payloads and [owned text](examples/basics/generics/17_affine_unwrap_or_text.anvl), including the absent case. L for nominal identity and structural tuple, array and function contracts. U for broader structural-record typing, subtyping and narrowing (G, T, E). | Validate an external JSON-shaped value and narrow safely without unchecked casts. |
| F17 | Advanced type relations, associated types, GADTs and type-level computation; Rust, OCaml, Scala, Haskell | U beyond the bounded core type system; traits remain D (G, T, H). | Typed expression evaluator or typed pipeline; measure proof burden and checker cost. |
| F18 | Modules, visibility, namespaces and abstraction boundaries; OCaml, Java, Rust, Perl | B for [public types](crates/anvl-elaborate/tests/source_public_nominals.rs) and [constants](crates/anvl-elaborate/tests/source_constants.rs) within a module. L for [import resolution, aliases, private access and re-exports](crates/anvl-resolve/tests/resolution.rs). The [provisional library](README.md#try-the-collections-library) shares the application module. U for general multi-module application delivery. | Multi-module API with private implementation, aliases and dependency errors. |
| F19 | Ownership, borrowing and alias control; Rust, C++, Swift | B for [explicit text moves, rejected reuse and selected-arm transfers](crates/anvl-elaborate/tests/source_records_text.rs), plus [read and inout calls](crates/anvl-elaborate/tests/inout.rs) with alias rejection and copyback of completed mutations on panic. L for the broader access model (M). | Combine a nested inout call with an affine move and a failing later argument, then check the surviving values. |
| F20 | Deterministic resource cleanup; C++, Zig, Python, Go | B for dropping unused owned fields (E) and [cleanup on a failed precondition](crates/anvl-elaborate/tests/source_contracts.rs). L for the wider unwind contract. D for custom destructors and U for general user-facing cleanup (G, M, H). | Acquire two resources; verify release on success/failure; separately qualify cancellation and abort boundaries. |
| F21 | Shared/cyclic data and automatic memory management; Java, C#, OCaml, Swift | D for broader memory families; existing directions are not production support (M, H). | Cyclic object graph with bounded retention and reclamation measurements. |
| F22 | Low-level layout, pointers, FFI, atomics and freestanding use; C, C++, Zig | D for general unsafe/FFI; experimental backend bridges do not supply a general source facility (G, H). | Call a small C ABI and round-trip a layout; isolate unsafe authority and target assumptions. |
| F23 | Recoverable failure, absence, exceptions and propagation; Rust, Java, Python, Zig | B for [Option/Result propagation](crates/anvl-elaborate/tests/source_propagation.rs) with Copy payloads, including a live text parameter and exact error type checks. [Owned Option payloads](examples/basics/generics/17_affine_unwrap_or_text.anvl) execute through matching. L for general affine `?` propagation and the distinct panic/ResourceAbort contracts. D for exceptions (G, R, E). | Failing multi-step operation with typed recovery; preserve distinct resource aborts. |
| F24 | Contracts, effects and explicit authority | B for [assertions, requires and ensures](crates/anvl-elaborate/tests/source_contracts.rs) on normal and failing paths. [Effect checks](crates/anvl-type/tests/effect_contract_resource.rs) cover declarations and calls. [Host tests](crates/anvl-host/tests/contract.rs) separately require an exact external grant for the tested Wasm capability. D for broader effect systems (G, R). | Trace one permitted effect across checking and host execution, then revoke its grant and verify the observable outcome. |
| F25 | Async tasks, structured concurrency and cancellation; C#, Swift, Kotlin | D for async/concurrency; compiler service cancellation is not source-language async (G, H). | Concurrent requests with timeout, cancellation and no leaked children/resources. |
| F26 | Channels, actors, isolation and synchronization; Go, Elixir, Erlang | D for actors/concurrency (G, H). | Bounded producer/consumer with backpressure, race and deadlock controls. |
| F27 | Supervision, restart, distributed recovery and upgrade | D for supervisors; U for general application-level recovery (G, H). | Inject worker failure and stale state; prove stated recovery bounds and authority preservation. |
| F28 | Compile-time computation, macros and derivation; Zig, C++, Rust, Scala | B for [checked constant evaluation](crates/anvl-elaborate/tests/source_constants.rs) with forward references, aggregate values, target widths, rejection reasons and lowering limits. D for general macros and reflection (G, H). | Derive a serializer; measure expansion limits, diagnostics and reproducibility. |
| F29 | Reflection, annotations and dynamic adaptation; C#, Java, PHP | D for reflection; U for a complete metadata/derivation API (G, H). | Schema-driven serialization without unchecked type assumptions or ambient capabilities. |
| F30 | Files, processes, networking, databases, time and cryptography | B for [CLI file input and loopback HTTP](crates/anvl-elaborate/tests/programs.rs). The host supplies UTF-8 text from one regular file up to 64 KiB or one POST body up to 4 KiB. [Stats](examples/stats/main.anvl) and [word count](examples/word_count.anvl) receive no file or socket handles. U for general-purpose I/O, databases, time and cryptography. | Check exact size boundaries, malformed UTF-8 and worker isolation across consecutive requests. |
| F31 | Packages, dependency resolution, publishing and compatibility | D for a package registry/stable ABI; repository supply-chain controls are not an ANVL package manager (G, H). | Hermetic two-package application with a reproducible dependency update and rollback. |
| F32 | Formatting, diagnostics, debugging, tests, REPL and editor workflows | B for [service diagnostics and checked repair candidates](crates/anvl-service/tests/protocol_service.rs). B for the source [runner](crates/anvl-elaborate/src/bin/anvl/testing.rs) with filtered file discovery, seeded byte properties, finite byte checks and bounded trace replay ([CLI tests](crates/anvl-elaborate/tests/testing_cli.rs)). L for the broader tooling design and U for a complete everyday developer experience (H). | Build, diagnose, repair and debug a failing source program from a clean environment. |
| F33 | Native, portable, embedded and host-language integration | B for portable telemetry (V), [standalone programs](crates/anvl-elaborate/tests/standalone.rs) on Linux and Windows x64, [hosted LLVM](crates/anvl-elaborate/tests/llvm_host.rs) for checked integers through 128 bits, floats and collections on the same hosts, [emulated Linux Arm64 workers](crates/anvl-elaborate/tests/arm64/guest.py), [Mac objects](crates/anvl-elaborate/tests/hosted_llvm/darwin.py) on both architectures, and one [LLVM scalar example](crates/anvl-elaborate/tests/llvm.rs) on [two emulated boards](crates/anvl-elaborate/tests/freestanding/boards.py). The [experimental browser adapter](examples/text-browser/run.mjs) uses a restricted text-input Wasm interface. U for production native delivery and parity across targets (H). | Same source workload on each claimed target, with startup, size and memory measurements. |
| F34 | AI-readable structure, safe edits, reproducible repair and recovery | B for [checked change proposals, stale approvals and recovery](crates/anvl-service/tests/protocol_service.rs) in the compiler service. U for broader gains in agent correctness or efficiency (H). | Frozen edit tasks, independently scored correctness, exact token usage when available and stale-edit negatives. |

## Native compiler roadmap

The [original proposal](experiments/native-backend-001/proposal.md#ordered-implementation-slices-after-approval) supplies these exit conditions. Task status tracks exact card IDs only. See M3 above for working code, revised backend choices and remaining qualification.

| Slice | Task status | Depends on | Deliverable and exit condition |
| --- | --- | --- | --- |
| M3-001 Native contract/admission | [in_progress](tasks/M3-001.json) | accepted 0044 | Bounded target/SDK/internal-ABI and result contracts, compatibility/unsupported diagnostics and closed tool adapter. Test missing/stale/escaped SDKs, bool/integer ambiguity, identity and authority controls before any lowering. Public schema/ABI decisions still require explicit approval. |
| M3-002 Scalar native vertical | no task card | M3-001 | Production verified-SSA-to-conservative-LLVM for the approved scalar subset; compile/link/run on declared x86-64 Linux profile. Complete source/SSA/independent/native equality, guarded failures, O0/O2 and valid-but-wrong controls pass. |
| M3-003 Calls, inout and aggregates | no task card | M3-002 | Versioned private call/panic/copyback/layout contract and production lowering; actual offset/stride/alignment queries and value-preserving faults qualify it. Reject unsupported alias/FFI/unwind shapes. |
| M3-004 Restricted native host/runtime | no task card | M3-003 | Explicit capability/runtime profile, independently recorded effects, partial I/O and panic prefixes; hostile-input/process containment, resource ceilings and fail/reap controls. No general networking/FFI/concurrency implied. |
| M3-005 Source debug and reproducibility | no task card | M3-003; M3-004 for host traces | Actual source PC/line/backtrace/variable and PanicInfo maps, deterministic diagnostics/cache admission and same/different-root rebuild tests; provenance-loss/stale-debug controls. Not just SSA line-1 markers. |
| M3-006 SDK/cross-target qualification | no task card | M3-004, M3-005 | x86-64/AArch64 Windows/macOS/Linux per-target SDK/license closure, object/link/execution and target-specific ABI/debug evidence. Account for missing SDK/host cells explicitly; acquire authority for external hosts/services as needed. Object-only or emulated evidence cannot silently earn native tiers. |
| M3-007 Optimization/assurance closure | no task card | M3-002 through M3-006 | Supported translation-validation checks, generated semantic-path/metamorphic fuzzing with reductions, directed UB/fault controls, representative compile/runtime/memory budgets and full M3 audit. Revisit alternatives where evidence changes. All guide target/tier gates accounted for before declaring M3 complete; RELEASE-001 unchanged. |

## Proof-program portfolio

Owner: [guide portfolio](anvl_unified_development_guide_v0_4.md). These are intended validation workloads and earliest eligible stages, not implemented-program counts. Active application status is above; later applications need their own scoped tasks.

| Reference program | First bounded slice | Primary proof surface | Earliest stage |
| --- | --- | --- | --- |
| Everyday AI-assisted CLI | File/configuration processing, deterministic tests, useful native or interpreted command | Language ergonomics, diagnostics, agent repair, startup, memory, size | M1C/M1E |
| Portable component system | Sandboxed plugin host plus independently built WebAssembly Components | Capability security, versioned interfaces, composition, portable deployment | M2 |
| Native backend service | HTTP/JSON service with persistence, observability, load and failure tests | Native backend, networking, concurrency prerequisites, deployment cost | M3 |
| Drop-in native library | Compression, serialization, parsing, or image operation callable through generated C and language bindings | ABI/FFI, zero-copy boundaries, packaging, incremental adoption | M3 |
| Embedded transactional database | Page store, index, transaction log, crash recovery, and bounded query subset before server or distributed features | I/O semantics, allocation, durability, fuzzing, recovery, performance | M3 core; M6 concurrency |
| Self-hosted compiler and integrated toolchain | ANVL frontend plus one executable for run, check, test, build, package, watch, and explain workflows | Expressiveness, bootstrap, incremental analysis, Bun-like integrated experience without JavaScript-compatibility scope [R112] | M4/M5; M7 packaging |
| Freestanding kernel or unikernel | QEMU boot, allocator, interrupts, tasks, syscalls, filesystem, and selected virtual devices rather than a Linux-compatibility claim | Bare metal, strict provenance, unsafe boundaries, atomics, drivers, reproducible system images [R115] | M6 after required gates |
| Embedded real-time controller | Sensor, control, or audio pipeline on simulation and at least two boards with fixed memory and deadline/power evidence | MMIO, interrupts, DMA, memory pools, timing, energy, OTA and hardware portability [R116] | M6 after required gates |
| Distributed message system | Three-node persistent queue with replication, partitions, leader loss, replay, duplicate handling, and backpressure | Memory model, cancellation, consensus, networking, partial failure, observability [R117] | M6/M7 after concurrency gate |
| Numerical or ML pipeline | Image/tensor or small inference workload progressing from scalar to SIMD and validated accelerator lowering | Numeric semantics, layouts, vectorization, device transfer, Python/native interop [R109] | M6 experimental pack |
| Convention-based web platform | Generated application with routing, models, migrations, validation, templates/JSON, authentication, jobs, tests, and deployment | Rails-like productivity, secure defaults, packages, database integration, operations [R114] | M7 |
| Native mobile/desktop application | Offline-first inventory or notes application with lifecycle restoration and native packaging | UI state, callbacks, platform bridges, resource limits, accessibility, form factors [R118] | M7 |
| Agent migration and maintenance system | Translate, verify, and maintain a real Rust, Go, or TypeScript component through the Foreign Semantic Graph | Semantic migration, structural patches, cross-language adoption, agent-independent replay | M1E substrate; M7 product |

### Focused conformance programs

| Program | Required pressure |
| --- | --- |
| Hostile-input parser | Malformed archive, image, document, or protocol data; bounded time/memory; fuzz minimization; denial-of-service and recovery behavior |
| Critical bounded component | Contracts, no-panic and bounded-allocation policies, reproducibility, proof status, small artifact and explicit runtime closure |

## Ecosystem path

Owner: [ANVL / FORGE / Performance Lab path](experiments/process-018/ecosystem-validation-path.md). Planned integration is not an implemented product or authorization to change other repositories.

Build a useful, versatile language and a coherent development experience, then
improve both through real applications and independently checked measurements.
The goal is demonstrated capability and worthwhile tradeoffs across workloads,
not a claim that one language or implementation wins every job.

| Project | Intended responsibility | Boundary |
| --- | --- | --- |
| ANVL | Express programs; compile and execute them with defined semantics, resource behavior and useful diagnostics. | A working application must exercise ANVL source, not hide its algorithm in the host implementation. |
| FORGE | Offer consistent project, environment, dependency, build, test, diagnosis and packaging workflows across supported languages. | Language-independent, not JavaScript-only or ANVL-only. Preserve native ecosystem semantics and escape hatches; unsupported capabilities stay explicit. No commands or adapters are implemented by this plan. |
| Performance Lab | Measure applications and toolchains, investigate failures and costs, and verify candidate improvements. | Measurements inform decisions; they do not supply their own correctness oracle or authorize autonomous repair. |

The projects should remain independently usable. Neither FORGE nor a Performance
Lab rewrite becomes a prerequisite for current ANVL delivery. Eventually porting
useful Lab/tooling components to ANVL is a dogfooding direction, subject to the
[migration review](CONTRIBUTING.md) and
[incremental bootstrap decision](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md),
not an immediate full rewrite. FORGE is a working name, not a branding clearance.

1. **Finish the existing developer alpha.** Follow the
   [application plan](experiments/log-cli-001/plan.md): qualify prerequisites and the complete
   log-analysis kernel, then streaming I/O, shared modules, the second CSV workload
   and the documented developer journey. Its frozen acceptance rows and platform
   scope remain unchanged; research completion is not application completion.
2. **Close one measured feedback loop.** After the required source and I/O support
   exists, scope a Lab measurement of an actual ANVL workflow and a small ANVL
   consumer, such as processing recorded measurements. Compare with the incumbent
   using independent expected outputs. Retain a reproducible baseline, a finding,
   a bounded change and its verification, or a justified rejection of that change.
   Keep measurement collection independent of the ANVL component being evaluated.
3. **Validate a small cross-language FORGE workflow.** Start with reproducible
   setup/build/test/measure operations over existing tools. Before claiming
   cross-language support, exercise ANVL plus a contrasting established ecosystem
   selected at the experiment checkpoint, not only JavaScript variants. Compare
   against each ecosystem's ordinary workflow, including overhead, diagnostics,
   locking, offline behavior and interrupted-operation handling. Treat consistent
   commands as an interface hypothesis, not evidence that underlying models match.
4. **Expand by a different demand.** Use the accepted
   [application portfolio](spec/decisions/0010-staged-proof-application-portfolio.md):
   services, database, integrated toolchain, web platform, kernel/embedded,
   distributed, numerical and other workloads after their prerequisites. Select
   the next useful vertical slice for the new capability or interaction it tests;
   do not start all applications together. Reuse the same measurement and evidence
   workflow without making that workflow the sole judge of correctness.
5. **Validate use and maintainability.** Preserve the alpha plan's real-user
   checkpoints and the existing [release review](tasks/RELEASE-001.json).
   Test clean setup, explanation/debugging, upgrades and recovery with users and
   bounded agent evaluations as separately authorized. Self-hosting, broad adoption,
   certification and universal performance remain separate, unproven outcomes.

The alpha and release checks retain their existing task mapping. New cross-project
integrations and ports do not yet have executable task scopes. Before executing
one, its owning repository needs a bounded task, responsible integrator, interfaces,
allowed inputs/actions, independent oracle, budgets and exit criteria. This map
adds no parallel tracker or changes to other repositories.
Independent preparation can overlap within CONTRIBUTING's work-in-progress limits.

For each slice use the existing cycle: real need, fixed acceptance examples,
decision-changing comparison where needed, behavioral TDD, integration and
measurement, then a recorded disposition and regression protection. Keep failed
and inconclusive candidates. Route fixes to the narrowest responsible layer:
application, library, compiler, runtime, tooling or language design. New semantic
or authority choices retain their approval gates.

### Application-to-language feedback carry-forward

Added 2026-10-05: [Sun's application-feedback example](research/languages/sun.md)
reinforces the existing cycle above. In each application's existing results or
upgrade record, retain the exact compiler/library/target, minimal reproduction,
workaround and measured cost, responsible language/library/tool/host layer, and
resolution or reopen trigger. Link the owning issue/experiment rather than create
a parallel tracker. At a relevant packaging upgrade include native linker/ABI
versions; at a tutorial change prefer tested source examples over drifting copies.
These are review duties for actual friction, not a new mandatory trial, another
LOG-005 gate, or permission for a Lab/FORGE rewrite.

### Convex-informed results-service candidate

Added 2026-10-01: the [Convex ecosystem research and unrun comparisons](research/languages/typescript.md#convex-ecosystem-follow-through--2026-10-01)
refine the existing database/web-service portfolio and possible Performance Lab
feedback loop. A future bounded results service could submit a synthetic run,
commit its pending analysis job atomically, recover interrupted work and update
a live result view through an isolated analysis component. Compare ordinary
queries/polling and explicit transactional job state first; the dossier owns
the alternatives, independent histories, failure controls and cost measures.

Current alpha closure stays first. Activate only after the required source,
host, storage and (when used) concurrency support has evidence and a real
consumer is selected. The owning repository still needs its bounded task and
cross-project authority. No Convex dependency/service, Lab implementation or
FORGE deployment is created here. Stateful components and durable workflows are
candidates, not mandatory language machinery or universal self-stabilization.

### Comparators for the existing application sequence

The October 1 [application ecosystem deep dive](experiments/process-018/ecosystem-comparison.md) adds
source-backed alternatives and unrun tests to this sequence, without starting
another portfolio. At the first resource-owning library consumer, use the shared
ZIO/Cats Effect/Effect composition comparison. For the cross-language FORGE slice,
compare ordinary pinned commands and explicit manifests with Dagger-style execution
graphs and Encore-style application models. Keep source-derived requirements
separate from grants, expose local/provider differences and test a native-tool exit.

For the results-service candidate, compare explicit transactional job state with
Temporal/Restate-style durable work and Convex/SpacetimeDB operation boundaries.
Add Zero-style optimism, Orleans-style actors or Materialize-style maintained
views only when the actual consumer needs their responsiveness, state ownership
or repeated-query benefit. Test each addition separately. The shared dossier
owns exact alternatives, independent histories, negative controls and costs.

The new requirements distinguish acknowledgement from authoritative observation,
include replay after code/schema changes and deduplication expiry, test revocation
and client-data retention, and measure cold reconstruction as well as steady work.
Benchmark samples must represent genuine identified execution, never cached output
relabeled as new measurements. No new toolchain, database, scheduler or service
is selected; alpha remains first and cross-project implementation still needs
its own bounded task and authority.

### Hybrid testing consumer gate

The October 1 [TesterArmy e2e comparison](experiments/process-018/ecosystem-comparison.md#hybrid-application-testing)
adds an optional application/FORGE testing route, not language machinery or an
alpha dependency. Activate when a real supported interface needs adaptable
journey tests; keep the current CLI's deterministic public-command tests and do
not invent a UI or adapter for this study. Compare ordinary scripts, live hybrid
steps and checked replay using identical fixed outcomes and required paths.
The shared review owns independent state fixtures, hidden faults, cost measures,
replay/authority limits and stop criteria. Performance Lab could measure those
trials, but its measurements cannot be their sole correctness oracle. Agent
workarounds must not hide broken required interactions. Cross-project execution, dependencies and
model usage still need the consuming task's scope and authorization. No trial ran.

### Agent tooling consumer gates

The October 2 [agent-engineering review](experiments/process-018/agent-engineering.md) assigns all eighteen
suggestions to existing B6-B10 owners and five shared, unrun comparisons. Reuse
durable jobs and hybrid testing above rather than creating parallel projects.
Context/memory/routing activates at the next authorized B8 usability trial;
tool authority/recovery at a changed action boundary; spend/privacy at the first
metered or sensitive-data consumer. Serving/cache/speculation requires a measured
bottleneck and actual provider/runtime control. Model training or a production
canary requires its own demonstrated need, data authority and release/rollback
scope. These are triggers, not newly opened implementation tasks.

Language/runtime foundations remain in ANVL; workflow, context and memory policy
belong in libraries/tools; model-serving optimization belongs to the serving
implementation. Agent logic, tool execution and storage have distinct authority
and lifecycle responsibilities, but need not be separately deployed. Compare a
single bounded process before distributing them. Independent storage maintenance
must not gain tool credentials or rewrite approval/effect history.

Finish the current alpha first. Later Lab/FORGE consumers may evaluate these
mechanisms under the existing cross-project scope gate; neither a Lab rewrite
nor a custom agent infrastructure stack is a prerequisite. All new comparisons
remain unrun, with no claims of model productivity, security or cost improvement.

## Ownership and limits

Use [DESIGN.md](DESIGN.md) for the full document map, accepted decisions and research. Update status, scope and evidence in the linked owners, then review and regenerate. This generator does not approve decisions, infer completion from test counts, execute programs, reconcile contradictory claims or prove evidence remains valid. Those remain explicit review and qualification duties.
