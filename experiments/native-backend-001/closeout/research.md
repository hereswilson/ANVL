# Reconciled research and candidate audit

2026-09-05. This is a post-measurement synthesis, not a changed preregistration.
Read with [earlier primary-source review](../research-review.md), its forty
[source records](../research.json), [seam audit](../seam-audit.md), and the
bound [report snapshots](evidence.json). Those earlier dated progress statements
are historical; this document supplies the current disposition.

## Evidence reconciliation

`check.py` reuses the P01-P03 checks and independent layout expectations rather
than adding a new oracle. Nine exact JSON reports are captured: the failed full
batch, successful P05/P08 repair batch, failed P05 report and six successful
campaign reports. Each snapshot must reproduce the original digest in
`batch-results.json`. The first batch's three changed source files are retained;
only P05/P08 required rerunning. P04/P06/P07 execution inputs did not change.
New closeout modules live below `closeout/`, outside the frozen batch inventory.

The strict local audit additionally checks actual reports/command logs, P04
IR and interpreter output classification, all 104 P05 objects/debug dumps and
52 debug-loss controls, P06 executable hashes and original GNU-time samples,
and P07 binaries/ordinary observations/independently checked held-out witness.
P08 is cross-bound to the actual P05 objects. It does not execute those binaries.
Portable recorded mode checks captured records and current inputs without
claiming that missing local scratch was executed. Digests establish identity,
not publisher authenticity, mathematical correctness or an independent reviewer.

| Obligation | Evidence now admitted | Remaining boundary |
| --- | --- | --- |
| P01 scalar seam | 72 binaries, 360 observations; scalar-results.json | Finite source u8/branch subset. |
| P02 exhaustive small domain | 655360 source/width pairs, 3932160 native evaluations | Repeated routes are not unique source cases or language-wide proof. |
| P03 calls/inout | 156 binaries, 6348 observations, 84 compiled faults; calls-results.json | Private ABI, source subset, no public/general FFI. |
| P03 host effects | 72 binaries, 12300 observations, 12 rejected 129th requests, 72 compiled faults; host-native-results.json | Graph fixtures, one bounded echo supervisor; not a general hostile-code runtime. |
| P03 layout | 108 binaries, 1836 observations, 108 queries, 108 compiled faults; layout-native-results.json | Width32/64 on the same x86-64 ABI, not native i386/AArch64 execution. |
| P04 UB/path checks | 44 tool cases; 180 source groups, 2196 observations and 180 wrong-oracle controls | LLVM interpreter only, executed paths, no translation theorem. Optimized success after raw UB earns no equivalence credit. |
| P05 objects/debug | 104 objects, 52 repeat pairs and debug-loss controls | Six LLVM object targets; only one GCC target. SSA projection debug, not ANVL source-variable usability. |
| P06 resources | All 72 sample groups, 336 compiler-child samples, 144 runtime processes; summaries recomputed | One warmup/five measurements per configuration, one noisy WSL host, common O0 driver, contained rather than guest-only RSS. |
| P07 extra checker | 11 rejected controls including equivalent-text rigidity, 6 binaries and 6 checker-cost samples | Detects one seeded rare-input defect missed by five boundary inputs, not by exhaustive checking; one closed scalar template. |
| P08 replay | 104 receipts and 1248 rejected controls | Source/SSA/tool/target/options/object/debug bindings, not semantic proof or agent productivity. |

All failed P04 preparation and P05/debug attempts remain linked through
`batch-development.json`, `batch-results.json`, `p04-review.md` and
`batch-review.md`. The two P05 causes were duplicate MLIR debug module flags and
different COFF output filenames embedded in debug bytes; the repaired runs use
one consistent filename without normalizing away byte differences.

## Research-stratum disposition

| Frozen stratum | Decision-relevant finding | Application / limit |
| --- | --- | --- |
| LLVM/MLIR semantics | Full conversion enforces declared legality; partial conversion may retain unknown operations. | N01 needs a closed final dialect set; extra legalization has cost, not a preservation theorem. [MLIR conversion](https://mlir.llvm.org/docs/DialectConversion/) rechecked. |
| Alternatives | Upstream scope is broader than the subset ANVL exercised. | All eight candidates below; no unmeasured candidate becomes a failed compiler or an eligible default. |
| Poison/undef/provenance | Invalid speculation/attributes can strengthen behavior to UB. | Keep explicit guards and weak attributes; P04 supports the existing [pinned manual review](../research-review.md), not all-path assurance. [LLVM UB](https://llvm.org/docs/UndefinedBehavior.html) rechecked. |
| Layout/ABI/runtime | Source width, storage layout, external calling convention and runtime are separate contracts. | P03 queries/copyback/effect traces qualify a private experiment representation. R24-R26 and the C11 layout follow-up remain applicable; exact production contracts are M3-001/003/004. |
| SDK closure | Cross objects do not supply target headers/libraries/linker/runtime. | Missing SDK fails closed. [Clang cross compilation](https://clang.llvm.org/docs/CrossCompilation.html) rechecked; current page is development documentation, not our tool pin. |
| Debug/provenance | Code correctness and useful debug mappings need different evidence. | P05/P08 satisfy bounded provenance feasibility; actual source line/variable/PC tests remain M3-005. [LLVM debugging](https://llvm.org/docs/SourceLevelDebugging.html), R27/R28. |
| Translation/mechanization | Existing theorems and validators cover different boundaries. | R12/R15/R16/R37-R40 were method-reviewed earlier. No Alive2 run or native theorem is claimed; P07 is a narrow additional experiment. |
| Fuzzing/reduction | Defined input-conditioned transformations and independent observations matter more than test counts. | R20/R21 informed compiled faults, rare-input and unchosen-branch controls. Generated semantic-path campaigns and reduction are mandatory M3-007 work. |
| Supply chain/isolation | Hash binding, trusted origin and OS containment are distinct. | Pinned local closure and native negative controls are bounded feasibility evidence; redistribution and production hostility remain separate gates. R05/R06/R32/R36. |
| Build memory/latency | Whole pipeline, tool startup and individual child peaks answer different questions. | P06 retains each, including contrary samples. No sum of child RSS, cold toolchain build, or in-process library-speed claim. R33 and batch-review.md. |
| Runtime/memory/size | Common driver/startup overhead and outliers prevent a useful speed comparison. | Runtime axis central ratings remain null. Retain object/executable sizes and measured samples; no guest-space theorem or application claim. R33/R39. |
| Model-independent tooling | Reproducible inspection can keep models out of authority without proving productivity. | P08 binds actual outputs; P07 exposes false-premise/rigidity costs. Keep all agent proposals subject to ordinary compiler checks. R11/R31/R34. |

All strata are resolved for this bounded architecture decision, not exhausted
as research fields or discharged as production obligations. The research is a
single-agent assessment, not an independent expert endorsement.

## Hard constraints

The ten frozen columns appear for every candidate in [comparison.json](comparison.json).
`pass` means demonstrated feasibility or a preserved authority restriction
within this gate's declared scope. It never means all safe source programs have
been proved, all targets supported, or owner approval already given.

For N01/N02/N03: verified-SSA comes from actual checked bridges and closed
admission; complete observations from P01-P03; no-source-UB-leakage is the
conservative checked-lowering contract plus finite negative/differential tests
(P04 supplements LLVM, not GCC); explicit-target-sdk is the pinned local
freestanding closure plus honest object identities; conservative-attributes
is the closed emission policy; bounded-authority-resources is the tested local
runner/supervisor policy; pinned-replay is the receipt chain and P08;
backend-neutral-interfaces, no-inferred-tier and owner-promotion are retained
task/proposal restrictions. These three are eligible for a reversible first
implementation recommendation. Production completion still requires the
separately listed implementation gates.

N04-N07 have ANVL-specific translation/cache/ABI/containment/replay gaps, recorded
as unknown, not offset by upstream popularity or ratings. N08's one checked
preoptimization template has neither full P03 coverage nor a standalone target
runtime; it cannot replace a native pipeline. Neither a compiler with unknown
requirements nor a missing test is silently called a semantic failure.

## N01

The guide baseline remains a serious option. Existing arith/cf/func conversions
provide reusable legalization and leave room for domain dialects. Our probe
does not demonstrate an ANVL-specific high-level optimization benefit from that
extra layer. P05 also exposed a real debug-metadata integration seam. The staged
pipeline and [conversion contract](https://mlir.llvm.org/docs/DialectConversion/)
support retaining MLIR for a later measured domain need; they do not require
making it mandatory for already lowered Core SSA.

## N02

Direct LLVM removes an intermediate conversion stage while preserving the
same mature target backend. P01-P05 provide comparable bounded semantic,
object and debug evidence to N01. It shares LLVM bugs and UB obligations, and
does not automatically provide a stable API, public ABI or debugger. Prefer it
as a reversible first implementation, not a universal speed winner. If it loses
semantic fidelity or requires a growing ANVL-owned domain optimizer, reopen
N01 before that cost becomes entrenched.

## N03

C/GCC is the strongest measured compilation-cost alternative and a useful
different-code-generator differential control. It is not dismissed for being
C. P06 compiler-pipeline medians are roughly 217-230 ms here versus about
570-2354 ms for N02 and 955-3108 ms for N01 across the frozen configurations.
The experiment calls pinned tools directly, not a complete production compiler.
N02's guarded-divide O0 median is worse than N01's; this contrary result stays.
GCC output size is not uniformly best. Explicit sequencing, integer/alias rules,
cross toolchains and emitted-C-to-ANVL debug mapping remain extra obligations
([C11 draft review](../research-review.md), R35). Preserve N03 as a control and
revisit if compiler iteration latency becomes the actual adoption bottleneck.

## N04

Cranelift is attractive for Rust integration, compilation latency and its
defined-IR/verification strategy. Its [current project page](https://cranelift.dev/)
lists x86-64, AArch64, s390x and riscv64. The already locked **0.135.1** source
`src/isa/mod.rs`, lines 108-144, independently confirms those feature-gated
backends (SHA-256 `fe1330cbeaabdf02c0b69e3ce974c9a1abe3448c40dabd387c7eb88c74231318`).
It distinguishes unsupported from build-disabled targets. Vendor performance
and component verification claims are not ANVL measurements or whole-compiler
proof. No standalone ANVL adapter was executed, so native obligations remain
unknown; retained Wasmtime use is not a substitute for that experiment.
Revisit before optimizing developer compile latency or adding a fast baseline.

## N05

The accepted M2 Wasm path remains useful and is not replaced by M3. AOT can
reuse it, but serialized native caches carry an engine/configuration/trust
boundary. [Wasmtime Module documentation](https://docs.wasmtime.dev/api/wasmtime/struct.Module.html#method.deserialize)
and the locked **48.0.1** `src/runtime/module.rs` lines 365-411 agree that
deserialization requires trusted, previously compiled bytes, not arbitrary
Wasm-style input validation (file SHA-256
`1c765e4a0ee3924c3e5685d000b3a235a4c23bdaa6dbc8b2ff68ed8279cd4ebb`).
Engine compatibility is not authenticity. No comparable AOT-cache campaign
qualified this seam. Native applications remain free of a mandatory Wasm runtime;
portable/sandboxed delivery continues under Decision 0040.

## N06

The [CompCert manual](https://compcert.org/man/manual001.html) describes a
semantic-preservation result with explicit input/output and environment limits.
The [3.18 distribution page](https://compcert.org/download.html) still restricts
the public compiler to evaluation/research/education rather than commercial use;
this is a distribution constraint, not legal advice or a rejection of proof.
A commercial edition is a separate choice, not authorized here.
[CakeML](https://cakeml.org/) is free software and reports both its verified ML
compiler and verified systems-language work such as Pancake. It should not be
rejected under CompCert's license or portrayed as necessarily forcing every
ANVL program through a managed SML runtime. Nevertheless, an ANVL semantic
correspondence and compatible native runtime/proof bridge do not yet exist.
That is the blocking unknown; the previously reviewed space/FFI papers explain
why it cannot be supplied just by attaching the compiler's theorem.

## N07

Owning a small emitter can minimize initial dependencies, but not the obligations
for encoding, calling conventions, relocations, debug, validation and continued
target maintenance. [QBE](https://c9x.me/compile/) provides a credible compact
maintained backend with C ABI and several targets, illustrating an alternative
to both LLVM and wholly custom code. It is contextual research under N07, not
an unregistered ninth measured candidate. No ANVL direct-emitter campaign exists.
Keep this open for a concrete constrained target/footprint problem, not a
speculative attempt to reimplement all of LLVM.

## N08

P07 produced useful scientific evidence: a checked template catches a real
rare-input defect missed by the five ordinary boundary inputs. It also rejects
semantically equivalent spelling and adds a Python/template trusted base and
process cost. Shared SSA admission and LLVM remain trusted; hashes do not prove
equivalence. That is not enough to require the mechanism for every native
function. Keep it as a research/test instrument. Revisit for untrusted proposed
lowerings or optimizations only after a wider experiment demonstrates unique
useful detection or a defensible efficiency region against ordinary validation,
with actual machine-output/optimizer boundaries covered. This follows the
earlier PCC/Crocus/Arrival reviews rather than claiming a new idea by naming it.

## Uncertainty, stopping and recommendation

The scale in comparison.json was documented after measurement and is explicitly
an engineering judgment rubric, not a preregistered numeric benchmark cutoff.
The eight original weights are unchanged. Complete central scores are undefined
because the runtime/memory/size axis is unknown. Excluding that axis explicitly,
N02 scores 62.17/100, N03 56.30 and N01 56.09. These partial scores describe 92%
of the frozen weight, not an overall ranking. N02 stays first under each further
single-axis removal, but plausible intervals overlap: all three eligible
architectures can win. Stronger future Cranelift or proof-bridge evidence can
also change the decision; their unknown hard requirements block selection now.

The recommendation is therefore **a reversible N02-first implementation with
N01 retained and N03 as a differential control**, not a mathematically best
backend. Improving microtiming precision would not discharge production ABI,
debug or target obligations. Those are assigned explicit next slices rather
than extending this finite experiment indefinitely. A different owner priority
(mandatory domain optimization now, or dominant compile-latency need) would
justify more targeted N01/N03/N04 work before approval.

This separation of mandatory requirements, uncertainty and proportional further
investigation is consistent with [NASA decision-analysis guidance](https://www.nasa.gov/reference/6-8-decision-analysis/).
It is a methodological reference, not NASA endorsement or certification.

Versioned docs.rs pages were unavailable during the refresh; the locked local
upstream sources above were read instead. Moving Wasmtime docs describe a
development version, so they did not silently replace the 48.0.1 pin. No tools,
libraries, paid services or new remote campaign were acquired for closeout.
