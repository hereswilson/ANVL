# Native architecture research: contract review

M3-GATE, 2026-09-04. This review informs experiments; it does not select a
backend. [research.json](research.json) records primary sources, claim limits
and specific paper follow-ups. [seam-audit.md](seam-audit.md) separates existing
ANVL behavior from missing native obligations. The original protocol is intact.

## What changes the experiment design

| Research stratum | Finding and consequence | Evidence and remaining limit |
| --- | --- | --- |
| LLVM/MLIR lowering | MLIR full conversion can enforce a closed legal operation set; partial conversion can leave unknown operations. Require complete final legalization and no unresolved conversion casts. | [MLIR conversion](https://mlir.llvm.org/docs/DialectConversion/), R09. Neither conversion mode proves semantic preservation. |
| Alternative architectures | Compare integration/proof/maintenance boundaries, not popularity. Cranelift, C, AOT and verified infrastructures solve different portions of the problem. | R03, R13–R19, R29–R30; candidate-specific implications below. All ANVL costs are unmeasured. |
| Poison, UB, attributes | An unchosen divide must stay unexecuted when its divisor can be zero. Panic cannot become LLVM UB: that can invalidate earlier I/O. Conservative lowering must establish range, validity, lifetime and alias facts before asserting them. | Release-pinned UB manual R07; [LangRef](https://llvm.org/docs/LangRef.html), R08; [MLIR arithmetic](https://mlir.llvm.org/docs/Dialects/ArithOps/), R10. Inference: use widened u8 arithmetic and guarded division first; test stronger assumptions as negative controls, not optimizations. |
| Layout/ABI/runtime | ISA identity does not determine calling convention or object/runtime contract. Explicit widths do not define a native ABI. | [AAPCS64](https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst), [Windows x64](https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-170), [Apple ARM64](https://developer.apple.com/documentation/xcode/writing-arm64-code-for-apple-platforms), R24–R26. Scalar tests leave aggregates, variadics, unwind and broader FFI unproved. |
| Cross-SDK closure | A multi-target compiler still needs the correct linker, sysroot and runtime inputs. Reject missing components before attempting publication. | [Clang cross compilation](https://clang.llvm.org/docs/CrossCompilation.html) and [toolchain components](https://clang.llvm.org/docs/Toolchain.html), R22–R23. Local example: the selected lld needs absent ICU 70. No ambient installation or target-SDK claim follows. |
| Debug/provenance | Correct values do not demonstrate correct debug information. Preserve source/node identities separately from code bytes and compare unoptimized/optimized mappings. | [LLVM debugging](https://llvm.org/docs/SourceLevelDebugging.html), R27; [Debug2 paper](https://arxiv.org/abs/2011.13994), R28. Debug2's detailed invariants and our actual native mappings still need evaluation. |
| Translation/mechanized validation | Alive2 checks bounded LLVM transformations; CompCert/CakeML prove different source/backend relations. Keep these proof boundaries explicit. | [Alive2 paper](https://web.ist.utl.pt/nuno.lopes/pubs.php?id=alive2-pldi21), [current tool limitations](https://github.com/AliveToolkit/alive2), [CompCert theorem](https://compcert.org/man/manual001.html), [CakeML](https://cakeml.org/index.html), R04/R12/R15/R18. None establishes ANVL-to-native correctness merely by integration. |
| Miscompilation testing | Differential testing and input-conditioned metamorphic variants are complementary. Well-formed wrong output must fail, and an unchosen branch can be an important control. | [Csmith](https://users.cs.utah.edu/~regehr/papers/pldi11-preprint.pdf), [EMI](https://web.cs.ucdavis.edu/~su/publications/emi.pdf), R20–R21. Preserve each variant's definedness and exact input set; do not treat a compiler majority as truth. Detailed generator/reduction methodology remains follow-up. |
| Supply chain/isolation | Authenticity requires checking provenance against expected identities. Native process authority needs explicit OS enforcement in addition to compiler checks. | [SLSA verification](https://slsa.dev/spec/v1.2/verifying-artifacts), [seccomp](https://kernel.org/doc/html/latest/userspace-api/seccomp_filter.html), R32/R36. Hashes prove identity, not correctness; resource limits are not a filesystem/network sandbox. No SLSA level or hostile-code containment is claimed. |
| Build latency/memory | Measure the actual route, including startup and intermediate tools, and distinguish warm tool invocation from clean toolchain build cost. | R03/R19 describe design motivations; [benchmark guidance](https://github.com/google/benchmark/blob/main/docs/user_guide.md), R33, informs repeated measurements. Vendor speed claims cannot supply ANVL scores. |
| Runtime/startup/size | Keep inputs runtime-dependent and verify result consumption; report harness, generated object/debug bytes and runtime closure separately. | R33. An optimization barrier alone does not guarantee the computation remains. Five samples on this host cannot establish application performance, energy use or another ISA's speed. |
| Model-independent tooling | A machine-checkable schedule or receipt can keep proposal generation outside the trusted base, but its checker must establish a useful property over the actual input/output. | [Transform dialect](https://mlir.llvm.org/docs/Dialects/Transform/), [PCC](https://people.eecs.berkeley.edu/~necula/Papers/pcc_fmcs97.pdf), [llubi](https://www.llvm.org/docs/CommandGuide/llubi.html), R11/R31/R34. Schedule handles need validity checks; deterministic replay and diagnostics are tooling proxies, not AI-productivity evidence. |

## Consequences for the eight frozen alternatives

- **N01, minimal MLIR → LLVM:** retain the guide baseline. Existing `arith`,
  control-flow and function dialects are sufficient to investigate the scalar
  seam without building a speculative domain dialect. Preserve the option for
  higher-level/domain transformations later; do not count that future value as
  measured benefit now. The extra conversion layer adds failure/provenance and
  tool-version boundaries as well as reusable infrastructure (R02/R09/R11).
- **N02, direct LLVM:** a credible smaller integration for already lowered SSA.
  It inherits LLVM's UB/attribute obligations, and must not make LLVM IR ANVL's
  public semantic or distribution contract. Both N01 and N02 use LLVM, so their
  agreement is correlated evidence (R01/R07/R08).
- **N03, restricted C:** use explicit types, sequencing, guards and a pinned
  toolchain. Wider checked operations may use supported overflow builtins or
  explicit limb arithmetic, but compiler extensions must be named (R35).
  C does not remove source mapping, aliasing, ABI or SDK obligations. A Clang C
  route would also share LLVM with N01/N02; do not call that three independent
  code generators. Prefer a pinned already-installed GCC execution control if
  its dependency closure is available within the frozen budget.
- **N04, Cranelift:** serious standalone integration candidate, with useful
  compiler-validation prior art. VeriISLE and allocator checking validate
  particular components; they do not imply every optimization, emitter, ABI or
  ANVL lowering is verified (R03/R13/R14). Pin the relevant release before
  asserting current capabilities or comparing compilation cost.
- **N05, Wasm AOT:** reuse can reduce new lowering work, but the result retains a
  runtime/configuration contract. Wasmtime native deserialization accepts
  trusted compiled code, not arbitrary safe Wasm. Bind provenance and engine
  configuration before admission; compatibility hashes alone are insufficient
  (R29/R30). Inventory retained Python and Rust engine versions separately.
- **N06, verified infrastructure:** higher assurance is possible only with a
  specified ANVL translation and compatible runtime semantics. CompCert's
  theorem stops at particular AST boundaries, and the public distribution has
  commercial-use restrictions; no purchase or commercial adoption is implied
  (R15–R17). CakeML offers another verified pipeline, with a different language,
  memory and proof integration problem (R18). Do not reject proof-based work
  because it is unfamiliar, or claim its theorem for an unproved bridge.
- **N07, direct native emitter:** small code generation is possible, but owning
  instruction encoding, relocations, register allocation, ABI and debug support
  is real work. QBE is contextual evidence that a maintained compact backend is
  also possible; it is not an added ninth candidate or a measured ANVL result
  (R19). Compare lifetime maintenance, not just a tiny initial assembly sample.
- **N08, evidence-carrying lowering:** compare a bounded checker against ordinary
  verified-SSA plus differential validation and available UB checks. Prior PCC,
  register-allocation checking and VeriISLE mean the general idea is not new
  (R13/R14/R31). Promote only a concrete incremental detection or efficiency
  benefit. A receipt listing trusted assertions or hashing wrong code is not
  proof; the checker must inspect the actual lowering and fail on targeted
  valid-but-wrong controls. Declining an unhelpful extra checker is a valid
  experimental outcome.

## Outstanding depth and evidence

The selected Alive2, Csmith and EMI methods have now also been read: refinement
queries distinguish new UB from value mismatch; finite unrolling bounds the
claim; Csmith's shallow coverage metrics showed little improvement despite
finding defects; EMI prunes only code uncovered by its fixed input set. Those
findings reinforce complete-observation checks and guard/unchosen-branch
controls, not test-count or coverage-percentage claims (R12/R20/R21).

The CompCert TCB paper's proof-checking/extraction and assembly-expansion sections
were also reviewed. Its historical well-formed-but-wrong instruction printing
and clobber-contract examples show why successful assembly alone is insufficient;
they are not claims about present CompCert defects (R16).

The following additional methods and limitations have now been reviewed:

- [Crocus, sections 3.1-3.3](https://cfallin.org/pubs/asplos2024_veri_isle.pdf):
  check applicability before equivalence so inconsistent specifications cannot
  produce a vacuous pass. Width cases and preconditions belong in the query,
  and concrete counterexamples should be readable in the original IR. This
  checks individual rules under trusted annotations, not other compiler stages.
  Consequence for N08: test false/narrowed premises as well as wrong code.
- [Arrival, sections 3, 5.2.3 and 6](https://cfallin.org/pubs/oopsla2025_arrival.pdf):
  selective rule chaining trades annotation burden for search cost. Validate
  actual instruction encodings, not just the symbolic descriptions. The
  AArch64-focused results retain solver timeouts and uncovered terms; external
  semantics remain a trust boundary. Consequence: keep unsupported/timeout
  outcomes distinct from pass and bind the actual output under inspection.
- [Debug2, sections 2-4, 5.3 and selected section 6 cases](https://arxiv.org/pdf/2011.13994):
  compare line, backtrace, variable-scope and parameter-value sets, not identical
  optimized step order. Reference correctness, deterministic execution and
  pointer exclusions constrain the inference. Diverse generators helped more
  than simple mutation in that experiment. P05/P08 must separate correct
  execution from usable debug mappings; our scalar runs do not establish both.
- [CakeML space costs, sections 1-2](https://cakeml.org/oopsla20.pdf):
  preserving an output prefix until resource exhaustion is weaker than exact
  behavior/liveness. Its safe-for-space argument uses compiler-specific IR,
  stack frames, upfront memory and GC assumptions. For ANVL, name which costs
  are measured, bounded or proved; a process memory cap proves no application
  space theorem and supplies no efficiency score.
- [CakeML I/O, sections 1-3](https://cakeml.org/vstte18.pdf):
  a verified pipeline still needs a model of FFI/OS behavior, including partial
  I/O. Its explicit assumptions include exclusive file access and omitted
  permission/directory modeling. P03 native host shims therefore need exact
  event/return contracts and independent checks; a compiler theorem alone
  cannot supply the external-world contract.

- [PCC, original printed pages 107-113, sections 2-3](https://homes.cs.washington.edu/~mernst/teaching/6.893/readings/necula-popl97.pdf):
  after failed text retrieval, the university scan was downloaded and inspected
  visually. The consumer recomputes conditions over actual code and checks the
  proof against its own policy/interface. Loop invariants and representation
  rules are explicit. The example ignores addition overflow and guarantees its
  postcondition only on termination. N08 therefore cannot substitute type/memory
  safety for ANVL's complete value, panic and effect behavior. Small-checker
  assurance also depends on the policy and formalization being sound.

The original PCC scan is retained at
`target/native-backend-001/necula-popl97.pdf`, SHA-256
`53dc6821c9e6ec014ee4fd3dc03c919c1987fdb0f62f14f0feac3321792b572c`.
Only the named method pages were inspected; no full proof replication, appendix
audit or transferable performance claim is implied by these paper reviews.

P01/P02 exact source fixtures are now frozen in `fixtures-p01-p02.json` before
bridge or candidate implementation. Next freeze the remaining probe-specific
tool/target contracts and P03–P08 detailed cases, implement
the fail-first checks, and collect all attempted results. Score only evidence
that actually exists, retain unknowns, run sensitivity analysis, and present
the owner decision. No production rework, baseline change, target promotion or
release authorization follows from this contract review.

## P03 call/ABI follow-up

The current LLVM call-convention, parameter-attribute and data-layout sections,
plus MLIR func/LLVM call documentation, were checked before the P03 source
exporter. [P03 contract](p03-contract.md) maps these sources to exact-signature
calls, explicit initialized scalar buffers and normal/panic copyback. The
representation is a reversible probe choice, not a production ABI preference;
large aggregate returns and richer conventions remain architecture tradeoffs.
The pinned LLVM tools must still validate the eventual native syntax/layout.

Actual source, SSA and independent-model evidence now qualifies the 13 frozen
source programs on Windows and Ubuntu. This establishes usable input projection,
not native call correctness, layout support or a new backend recommendation.

### Native calls/inout follow-through

Before emitting memory operations, the current primary
[MLIR LLVM alloca](https://mlir.llvm.org/docs/Dialects/LLVM/#llvmalloca-llvmallocaop),
[GEP](https://mlir.llvm.org/docs/Dialects/LLVM/#llvmgetelementptr-llvmgepop),
[load](https://mlir.llvm.org/docs/Dialects/LLVM/#llvmload-llvmloadop), and
[LLVM alloca contract](https://llvm.org/docs/LangRef.html#alloca-instruction)
were checked. These moving references guide implementation; actual syntax and
compatibility were validated with the pinned LLVM 23.1 tools, not assumed from
documentation alone. All 156 baseline native variants compiled, linked and
matched complete observations on their first implemented campaign.

The frozen private ABI uses entry-allocated initialized buffers and exact
two-pointer function signatures. Source checked-call updates are copied before
branching on panic, including the original panic owner/site. No LLVM overflow,
alias, inbounds or dereferenceability assumptions are introduced. These choices
reduce the experimental ABI surface; they do not establish the best production
calling convention or a speed advantage. P06 must measure the buffer/copy cost.

The 84 compiled faults test lost normal/panic updates, swapped slots, incorrect
panic owner or call result, a reserved-slot write and a noncanonical bool. All
are detected by complete observations or strict framing. Shared admission,
arithmetic helpers and ABI/runner can still hide common-mode errors. The source
and independent-model agreement is useful evidence, not an independent proof
of those native mechanisms; graph-only host events and layout are next.

### Host I/O preparation

The existing `component_host.rs` graph builder is the semantic authority for
these probes; no source host-call syntax was added. The original CakeML FFI
review motivates separating the guest's returned value from externally observed
effects. The native supervisor must construct events from actual requests and
responses it services, not trust a guest event list or preload expected replies.

Primary [Python selector documentation](https://docs.python.org/3/library/selectors.html)
confirms that Unix pipes can use readiness-based I/O while Windows pipes cannot
use that interface. Keep actual supervisor execution in Ubuntu WSL. Linux's
[read](https://man7.org/linux/man-pages/man2/read.2.html) and
[write](https://man7.org/linux/man-pages/man2/write.2.html) contracts require
partial transfers, EOF and failures to be handled explicitly. The Open Group
pages returned 403; the Linux man-pages project is the reference for this Linux
runtime. [Python process documentation](https://docs.python.org/3.12/library/subprocess.html#subprocess.Popen)
informs bounded stream handling and explicit terminate/reap behavior.

The frozen wire protocol allows one invocation at a time and at most 64 per
process. Only the fixed byte echo interface is reachable. The supervisor must
reject request 129 before service, preserving the already serviced 128-event
prefix separately from the rejection. Native return/panic/inout is decoded only
through the existing canonical frame rules. External host supervision and these
I/O rules remain **implementation and execution obligations**, not established
by the newly qualified graph exporter or deterministic native text checks.

### Host execution follow-through

The subsequent native campaign implements those obligations: a stdlib selector
loop exchanges real framed requests and replies inside the unchanged sandbox,
while the comparison oracle stays outside response authority. Events are
committed only after a full reply write; byte-at-a-time tests qualify partial
I/O. Complete observations across 72 binaries match, and twelve actual 129th
requests are rejected before service with their prior 128 events preserved.

The 72 compiled controls demonstrate why checking returned values alone is
insufficient: removing calls or swapping request arguments while retaining
their original returned values still corrupts the externally observed trace.
Extra/post-panic events and wrong response use/copyback are also detected. No
compiler diagnostic or abnormal exit substitutes for semantic detection.

This is evidence for the bounded implementation, not a CakeML-style FFI theorem
or a general security proof. Pipe delivery does not prove guest consumption,
and the common supervisor/decoder/projection and shared LLVM pipeline remain
trusted/correlated. The routine gate validates retained evidence, not fresh
native execution. P03 layout, quantitative P06 costs, wider P04-P08 coverage,
candidate comparison and owner architecture approval remain separate work.

### Width-sensitive aggregate preparation

Rechecked the current primary [LLVM data-layout contract](https://llvm.org/docs/LangRef.html#data-layout),
[structure representation](https://llvm.org/docs/LangRef.html#structure-type),
[load alignment](https://llvm.org/docs/LangRef.html#load-instruction), and
[MLIR LLVM operations](https://mlir.llvm.org/docs/Dialects/LLVM/). Native target
layout and ANVL source usize width are separate inputs: a usize32 probe can run
on the x86-64 test runner without claiming native i386 execution. Natural
padding/alignment must be checked against actual compiled offsets, not inferred
from matching flattened values. Overstated alignment can introduce undefined
behavior; unproved alias, overflow and inbounds assumptions remain rejected.

The fixed graph corpus deliberately separates construction evaluation order
from record declaration order, exercises nested padding and array stride, and
includes high-bit/max-width arithmetic and bounds failures. Full-width usize64
cannot share the older scalar probe's high-bit panic encoding. A separate tag
and scalar-leaf-only wire excludes padding from observations. An independent
recursive layout calculation supplies expectations, not native execution proof.

This is a conservative reversible probe design, not evidence that natural layout
beats packed layout or that the chosen wire is a good production ABI. Actual
MLIR/LLVM/GCC syntax, object layout, optimizer behavior, compiled fault detection
and resource costs remain to be measured with pinned tools. The graph exporter
and independent model agree on the 306 fixed cases per host, while shared Rust
construction/projection and future shared lowering logic remain correlation
risks. No language change or architecture promotion follows from preparation.

The public [WG14 N1570 C11 committee draft](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf),
sections 6.2.5p20 and 6.7.2.1p14-17, also specifies contiguous array elements,
declaration-ordered structure members, implementation-defined alignment and
possible internal/trailing padding. For the pinned GCC C11 route this supports
checking actual `sizeof`, `_Alignof` and field offsets rather than treating
Python arithmetic as native evidence. It is a draft language reference, not an
x86-64 ABI specification or proof of the forthcoming emitted C code.

### Native layout execution follow-through

The subsequent pinned-tool campaign closes the preparation's actual syntax and
layout-query gap for the frozen nine graph families, not for all native programs.
The [MLIR LLVM operations](https://mlir.llvm.org/docs/Dialects/LLVM/) and
[LLVM load contract](https://llvm.org/docs/LangRef.html#load-instruction) were
rechecked while implementing typed allocations/GEPs and conservative alignment-1
loads/stores. No inbounds, overflow, alias, readonly or dereferenceability promises
were added. GCC uses actual `sizeof`, `_Alignof` and field offsets; LLVM/MLIR use
typed pointer offsets for size, wrapper alignment and member/element offsets.
The native query code never embeds the comparator's Python layout arithmetic.

All 108 baseline binaries agree with 1836 independent full observations and 108
query frames (84 aggregate records). All 108 valid-but-wrong compiled variants
exit normally and receive their planned mismatch class. In particular, 18
layout-query faults preserve all returned values while changing offset/storage
evidence: this experiment demonstrates why flattened result testing alone is
insufficient. Explicit reserved-word corruption models a leak without relying on
indeterminate C padding, and suppressed bounds faults return zero without an
invalid memory access. These are detection controls, not proofs of UB freedom.

The memory-backed SSA representation makes the three paths easy to compare but
shares lowering logic and can introduce extra stack storage/copies; P06 must
measure whether optimizers remove those costs. No packed-layout comparison,
second native ISA, production ABI or superior performance is inferred. The
record checker adds graph-derived inventory and independent observation replay;
common admission, projection, transport and LLVM remain trusted/correlated.
See layout-native-results.json for exact input/artifact hashes and result classes.
