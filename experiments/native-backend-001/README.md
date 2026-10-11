# Native backend architecture gate

Status: Decision 0044 accepted; M3-GATE complete; next is M3-001 native contract/admission.
Current closeout: [tracked process](closeout/plan.md), [reconciled research](closeout/research.md),
[comparison](closeout/comparison-results.json), [proposal](proposal.md).
Evidence admission, fourteen focused tests on Windows/Ubuntu, strict local artifact audits and the full
acceptance-promotion repository gate pass. C1-C6 are complete; [owner review](closeout/owner-review.json)
records approval of the unchanged proposal.
Earlier sections below preserve historical checkpoints.
UPGRADE-001 completed at `a94b47d8c0f804dadd1dcab64cfd3ad30da43f66` before this
gate started. Three scalar native experiments now run; no production backend
or new target support is implemented here.

The [task](../../tasks/M3-GATE.json) and [preregistration](preregistration.json)
preserve the guide's MLIR-to-LLVM baseline while comparing seven alternatives,
including a separately tested evidence-carrying lowering synthesis. Hard
semantic/security constraints precede cost ratings; unknowns are not passes.
The protocol test first failed on the missing protocol, then passed its baseline
and twelve unsafe-policy mutation controls. This is preparation-contract TDD,
not native lowering evidence.

Run the preparation check with:

```powershell
pwsh -NoProfile -File experiments/native-backend-001/test-protocol.ps1
```

The [code-seam audit](seam-audit.md) and [research contract review](research-review.md)
now map existing interfaces and primary-source findings to all twelve research
strata and eight candidates. Selected Alive2, Csmith and EMI methods have also
been reviewed; the remaining paper-specific follow-ups are named, not hidden.
[P01/P02 fixtures](fixtures-p01-p02.json) freeze five real-source arithmetic
programs over every u8 pair at widths 32/64, plus guarded division branches.
The standalone [bridge](bridge/src/main.rs) now compiles those actual sources,
exports a closed scalar subset of `VerifiedProgram`, and preserves input-only
graph/ordinal projections. Native emitters receive SSA only, not oracle
answers. Unsupported shapes fail closed. The [fixture clarification](fixture-clarifications.md)
records the existing panic-payload representation without changing the freeze.

Fail-first Rust export tests and Python response-validation tests now pass.
Windows and Ubuntu/WSL each agree with the independent model on 60 boundary
observations across 12 source/target combinations; all 32 response-corruption
controls are detected, 12 exact replays match, and three malformed/oversized
process inputs are rejected. Both hosts produce the same canonical observation
stream digest. These bridge-only counts are separate from native execution
below. The two Rust implementations remain correlated; the Python model is
separate, but trusts the pinned producer's source-to-input projection.

Run the aggregate-integrated bridge and lightweight scalar checks with:

```powershell
pwsh -NoProfile -File experiments/native-backend-001/check-bridge.ps1 -Python <python-executable>
```

`ANVL_NATIVE_PROBE_PYTHON` may select an existing Python executable; otherwise
the check uses `python` on Windows or `python3` on Linux. No interpreter is
downloaded or installed. The standalone Cargo lock uses the same versions and
checksums as the root lock for every external package. No production crate or
workspace changed. Bridge subprocesses have a 60-second timeout and bounded
request/interpreter inputs. These checks do not qualify native execution
containment by themselves. The separate native campaign applies its own
namespace/syscall/resource boundary, described below.

The owner approved a batch workflow on 2026-09-05. [Batch plan](batch-plan.md)
and [frozen probes](batch-probes.json) now cover the remaining P04-P08 modules.
All five modules now have passing campaign receipts in [batch results](batch-results.json),
with focused Windows/Ubuntu checks and a passing full repository gate. The first
batch passed P04/P06/P07, exposed two P05 harness defects and withheld P08.
After real fail-first repairs, the P05/P08 rerun passed. [Development evidence](batch-development.json)
preserves the initial cycles and earlier P04 failures; [batch review](batch-review.md)
records the later repairs, research and interpretation limits. This is probe
execution evidence, not final native-gate or architecture approval.

- P04: 44 qualification cells; 2,196 complete comparisons and 180 wrong-oracle controls.
- P05: 104 cross-target objects, 52 identical repeat pairs and 52 debug-loss controls.
- P06: 72 sample groups (12 warmups, 60 measured), including 144 runtime processes.
- P07: 11 checker controls, six compiled witness/boundary comparisons and six cost samples.
- P08: 104 exact replay receipts and 1,248 rejected corruption controls.

Run focused checks with `python -B experiments/native-backend-001/test-batch.py`.
The bounded Ubuntu matrix entry point is
`python3 -B experiments/native-backend-001/native_batch.py`; it retains isolated
failures, blocks dependent work, and runs cost measurements without concurrent
heavy campaigns. `--groups` selects groups and includes their prerequisites.
Neither this command nor its preparation authorizes production code or a new
native platform tier. P07 deliberately tests a rigid, non-clean-room structural
checker; shared admission and translation-design assumptions remain correlated.

The [closeout checker](check.ps1) now admits the full batch evidence, checks
exact coverage and recomputes statistics, the eight-candidate comparison and
sensitivity. It checks the package's bound files and rejects premature owner
promotion. Run `pwsh -NoProfile -File experiments/native-backend-001/check.ps1`
with `ANVL_NATIVE_PROBE_PYTHON` set where needed. This default is portable
recorded-evidence review, never fresh native execution; `-LocalArtifacts` also
requires the retained local reports, objects, interpreter outputs and cost files.
Neither mode executes captured native commands. The ordinary repository gate
runs this checker after the earlier bridge/record suites.

Accepted Decision 0044 authorizes reversible N02-first implementation, retaining
MLIR, C/GCC comparison and the existing Wasm backend. Complete central scores
remain undefined because runtime/memory/size is unknown; partial scores and
overlapping intervals are explicit. Approval-promotion validation is complete;
M3-001 defines bounded native contracts and fail-closed tool admission before production lowering. RELEASE-001 is unchanged.

The accepted decision changes the specification-graph identity, not language rules
or semantic configuration. Five current authority envelopes were refreshed;
historical campaign identities remain unchanged. A rebuilt Windows layout probe
is separately requalified against all 18 frozen SSA/fixture cells and 306 complete
observations, with 18 exact repeats, 40 transport faults and 3 process rejections.
It reuses the original two codec/emission test methods and 54 mutation-text checks.
The original producer-coupled tests and native receipts stay frozen: Windows
validates their recorded evidence; Ubuntu also freshly reruns the 78 malformed-SSA,
constant and layout-math controls using its original frozen executable. This is
not a fresh native machine-code campaign. [Validation receipts](closeout/validation.json)
retain both failed aggregate attempts and the repaired current-producer checks.

## Research and tool preparation

- LLVM 23.1.0 is available. Its release notes include IR and API changes, so
  moving documentation or an unpinned system compiler cannot define our native
  contract. [Versioned release notes](https://releases.llvm.org/23.1.0/docs/ReleaseNotes.html)
- MLIR supports staged conversion through its LLVM dialect; using it does not
  remove ANVL's own lowering proof obligations. [Official lowering tutorial](https://mlir.llvm.org/docs/Tutorials/Toy/Ch-6/)
- Cranelift is a serious general native-backend alternative, not only a Wasm
  implementation detail. Its published performance comparisons are hypotheses
  for our workloads, not transferable ANVL measurements. [Project description](https://cranelift.dev/)
- Alive2 documents limits on interprocedural transformations and requires a
  compatible LLVM build. We cannot claim whole-pipeline translation validation
  simply by including it in a diagram. [Tool documentation](https://github.com/AliveToolkit/alive2)

The initial WSL inventory found GCC and Rust but no standalone LLVM/MLIR tools.
The official LLVM 23.1.0 Linux x64 archive is approximately 2 GB. It is now
downloaded in task-local scratch storage; its digest and detached release
signature passed verification against the release keys linked by LLVM.
[Verification evidence](toolchain-verification.json) records the fingerprint,
trust assumptions and warnings. The selected extraction stays within the frozen
scratch budget; [runtime inventory](toolchain-runtime.json) pins executable and
WSL shared-library hashes. Twelve tools pass clean-environment version checks.
The bundled lld remains unused because ICU 70 is absent; this is an explicit
toolchain gap, not permission for ambient installation. The pinned LLVM license
was retrieved; complete redistribution license packaging and native target SDKs
remain release/implementation obligations. No tools were installed globally,
and no general performance result exists yet. The local scalar execution SDK is
separately pinned in [local-sdk.json](local-sdk.json). Installed WSL
GitHub CLI 2.45.0 is available for repository operations; it is not a dependency
of bridge replay.

The reusable seams identified so far are the checked-source elaborator,
Core SSA verifier/interpreter, independent Python model and mechanized bridge,
portable artifact binding helpers, and existing target/profile authority.
Their native applicability and remaining obligations are recorded in the audit.
Remote M2 evidence establishes a bounded Wasm host crossing, not a native SDK or ABI.

## Actual scalar native execution (P01/P02 checkpoint)

The immutable [scalar contract](scalar-native-contract.json) and its
[pre-execution clarification](scalar-contract-amendments.md) define a private
x86-64 test ABI and explicit tool/runtime closure. Source widths 32 and 64 use
the same x86-64 u8/bool adapter: this is **not i386 execution**. Widened unsigned
arithmetic and explicit guards preserve language panics; no speculative LLVM
overflow/alias assumptions are supplied.

- Three emitters consume the checked SSA: existing MLIR dialects to LLVM,
  direct LLVM IR, and freestanding C through GCC. LLVM routes share a backend;
  all routes share admission, representation and the Linux syscall harness.
- All 72 baseline binaries passed five complete observations each: **360**
  observations, preserving values or panic payload/subject and empty event/inout
  fields, at O0/O2 and both source widths. No mismatch or failed compiler
  attempt occurred in the first implemented native smoke run.
- All **72 compiled semantic mutants** were detected: changed operator/branch,
  missing overflow/division guard, wrong panic payload/subject. Each compiled
  and linked; syntax failure never counted as fault detection. The real red
  run used no-op injection and correctly failed. Exact one-input reproducers,
  original SSA/expectations, outputs and native artifacts are retained.
- Eleven SDK/containment controls passed before native candidate execution:
  missing/stale tools, I/O, denied open/socket/fork/mmap, partial/excess input,
  nontermination and output flooding. The payload sees only one read-only
  executable, no host directories/network, and bounded time/address space/output.
  Stateless seccomp still permits re-exec of that executable; it is not a
  call-once filter or certified hostile-code runtime.

[scalar-results.json](scalar-results.json) records completed evidence and input
pins. The **full exhaustive campaign passed**, retained at
`target/native-backend-001/scalar-jgtbqmcy`: 655360 source/target inputs,
3932160 native evaluations, 60 complete cells, 160 input batches and 960
successful native commands, without skipped pairs or mismatches. Source,
SSA and independent expectations agree with every decoded native observation.
Final stream, command and artifact digests are recorded. Detailed per-command records and full observations
for smoke/fault controls stay in task scratch; hashes bind their summaries.

`check-bridge.ps1` now reruns 36 deterministic emission checks, 288 malformed-SSA
rejections, full-domain batching/accounting checks, and a recorded-evidence
checker with 23 corruption controls. This lightweight gate is model-free and
does **not** rerun native execution. Missing local native artifacts on another
checkout do not become an execution claim; the gate still checks source pins
and exact recorded cell coverage. Full native replay uses the pinned WSL SDK:

```bash
python3 -B experiments/native-backend-001/test-native.py
python3 -B experiments/native-backend-001/test-mutations.py
# Use the successful smoke directory printed by test-native.py:
python3 -B experiments/native-backend-001/exhaustive.py target/native-backend-001/<smoke-directory>
```

These are bounded semantic microprobes, not performance benchmarks or a
whole-language proof. Calls/inout/effects/layout, target objects, debug mappings,
repeatable resource measurements, the N08 comparison and the owner decision
remain required. Production code, public schemas and RELEASE-001 are unchanged.

## P03 checked-source export checkpoint

[P03 source fixtures](fixtures-p03-source.json) freeze 13 real programs and
1058 source/argument/width observations before implementation. The separate
`p03` binary exports actual verified calls, access tokens, checked-call edge
projections and ordered entry commits. It rejects recursion, oversized signatures,
unsupported ownership/types and requests outside the frozen source/id registry.
No production crate, existing scalar exporter or P01/P02 input changed.

Windows and Ubuntu/WSL each passed all 1058 source/SSA/independent agreements,
26 exact replays, 54 response/input-projection corruption controls and three
malformed/oversized process inputs. The canonical complete export and observation
digests match across hosts. This covers nested and panic copyback across all u8
entry values, local inout, bool/read calls, mixed updates and 16/17/128 ordered
inout parameters. It is **source-export evidence, not native P03 execution**.

[p03-results.json](p03-results.json) binds source pins, complete per-cell digests
and both host logs. The normal bridge gate reruns the corpus and checks it against
the record, with eight corrupted-record controls. Missing historical scratch logs
on a fresh checkout do not imply fresh execution on both hosts; the current-host
replay still checks its exact observations and source pins. Producer executable
hashes describe the recorded builds, not a cross-host binary-identity claim.

The [P03 contract](p03-contract.md) records the researched ABI direction and
remaining host/layout work. The Python wrapper reuses the independent model and
input-only projector by adapting schema tags in copies; it does not deserialize
a Rust proof or independently verify serialized SSA. Closed native admission,
exact ABI framing/decoder tests, actual N01/N02/N03 execution, native copyback
faults and externally collected host effects are still required before P03 closes.

## P03 native calls/inout checkpoint

The preceding source-only checkpoint is preserved unchanged. The subsequent
[private ABI freeze](p03-native-abi.json) and [compiled-fault freeze](p03-faults.json)
now have actual evidence in [calls-results.json](calls-results.json):

- **156 native binaries / 6348 complete observations** pass across MLIR/LLVM,
  direct LLVM and GCC C, O0/O2, and both source widths. This includes nested
  calls, normal/panic copyback, mixed bool/u8 updates and 128 inout parameters.
- **84 compiled wrong-code controls** are detected: 48 complete-observation
  mismatches and 36 invalid observations. None is a compiler syntax failure or
  abnormal termination. Exact native artifacts and one-input reproducers are
  retained in task scratch, with recorded hashes.
- Closed SSA admission accepts 26 source/width exports and rejects 46 targeted
  malformed variants. All 78 emission texts are deterministic. Codec tests
  compare 1058 complete encodings and reject 22 noncanonical frames.
- Fourteen SDK, containment and input-framing controls pass before native
  candidate execution. The unchanged OS sandbox is reused; the bounded runner
  permits 64 input frames and rejects a 65th. It gains no ambient authority.
- Five real red/green cycles cover admission, emission, native compilation,
  compiled-fault detection and evidence accounting. The codec is additional
  regression coverage, not a separately claimed fail-first cycle.

The private ABI uses exact-signature pointers to initialized u64 buffers and an
explicit tagged outcome, with ordered copyback on both normal and panic paths.
It supplies no alias, overflow or dereferenceability promises. This keeps the
probe reversible but adds buffers/copies; efficiency is **unmeasured** until P06.
Both source widths execute on x86-64 Linux, not two native machine ABIs.

The new adapter reuses the existing compiler pipeline, scalar arithmetic helpers
and containment. Its scoped emitter hook is sequential-only. There is no new
dependency or production crate change. Shared admission, representation, ABI,
runner and (for N01/N02) LLVM remain correlated trust boundaries.

`check-bridge.ps1` includes fresh admission/emission/codec replay and 15 native
record-corruption controls. It checks exact input pins and recorded coverage;
when local scratch exists it also verifies binary, SSA, observation and
reproducer hashes. It does **not** rerun the heavy native campaigns or claim
fresh native execution on a checkout without those artifacts. Native replay:

```bash
python3 -B experiments/native-backend-001/test-calls-native.py
python3 -B experiments/native-backend-001/test-calls-mutations.py
```

The baseline pins inputs before and after execution. Mutation source pins were
captured after that campaign; code remained unchanged during it. This difference
is explicit in the record. P03 graph-only host effects with externally collected
events, width-sensitive layout, the remaining P04-P08 work, architecture
comparison and owner approval are still required. No target tier is promoted.

## P03 host export and native-text checkpoint

The [host contract](p03-host-contract.json) freezes the existing graph builder,
six fixture families and input-only `trace/echo` transcripts. Normal, panic,
nested-normal and nested-panic cases cover every u8 argument at both source
widths; 128/129-request cases check the host boundary. The graph contains real
untaken host calls and, for panic cases, a host call whose argument panics first.
These are **verified graph fixtures, not source host syntax**.

[host-source-results.json](host-source-results.json) records **2052** complete
graph/SSA/independent observations, 12 exact replays, 42 transport-corruption
controls and three process-input rejections on each of Windows and Ubuntu.
All fixture, SSA and complete-observation digests agree. The source input and
output digests are [frozen before native lowering](host-fixture-freeze.json).
The source evidence checker rejects 16 corrupted records and verifies local
receipt hashes when available; missing scratch is never a fresh-execution claim.

The build adapter reuses exact hash-guarded portions of the existing Rust fixture
builder and exporter, adding only host operation/effect projection. It fails if
an input or extraction seam changes. Generated sources remain in Cargo's build
artifacts. This is a bounded experiment reuse mechanism, not a stable library
API. All 31 external locked packages are identical existing bridge packages,
including version, registry source and checksum. Historical producers and
production files are unchanged.

The real first export attempt stopped because a scalar-only zero event budget
had been copied into the host driver. The [clarification](p03-host-amendments.md)
sets the oracle event budget to 129, matching its already-frozen request count;
the native supervisor limit remains 128. A separate fail-first interface test
caught and fixed accepting a bool argument for the byte-only host interface.
Neither failed attempt is discarded or counted as successful evidence.

Closed native host admission now accepts 12 frozen exports and rejects 24
malformed variants; 36 deterministic N01/N02/N03 texts contain an explicit
external `anvl_trace` call. A private signature stub lets the existing call
validator check types; its placeholder body is replaced by the actual external
call before emission. IO propagation is checked before this transformation,
and no pure/readonly/noalias assumptions are added. The extra private function
limits this adapter to seven input definitions. The scoped emitter hook is
sequential-only. Both are experimental limits, not source-language restrictions.

`check-host-bridge.ps1`, included in the aggregate bridge gate, reruns the source
corpus, admission/text checks and recorded-evidence validation. Six real
fail-first cycles cover export, interface admission, independent transport,
native admission, native text and source-evidence accounting. **No native host
execution has occurred at this checkpoint.** Next implement and qualify the
external bounded request/response supervisor, compile all 72 variants, require
12300 complete native observations and 12 external 129th-request rejections,
and exercise compiled omission/order/extra-event faults. Width-sensitive layout
and the remaining M3-GATE obligations are unchanged. This paragraph preserves
the pre-native checkpoint; the following campaign now supplies its host execution.

## Actual native host effects

The [native plan](host-native-plan.json) was specified before the supervisor
implementation and candidate execution. [Recorded results](host-native-results.json)
bind **72 binaries, 216 processes and 12300 complete observations** across
N01/N02/N03, O0/O2 and both source widths. Every complete return/panic, ordered
host event and inout update agrees with the original graph, SSA and independent
model. All **12** 129th-request attempts are separately rejected outside the
guest, before response; each retains the 128 serviced events. They are not
complete-equivalence successes or ANVL panics.

The dependency-free supervisor uses stdlib nonblocking Unix pipes and the
unchanged compiler/sandbox helpers. It receives SSA and arguments, never expected
observations. Only the current invocation is sent, and an event is recorded
after its entire validated echo reply is written. That establishes pipe delivery,
not guest consumption. Guest-supplied event lists have no authority. Deadline,
framing and output failures terminate/reap the process rather than retry it.

Protocol tests cover 31 split requests, bytewise replies/completions, two-row
independent agreement and 18 positive/negative control families on Windows and
Ubuntu. Actual execution passes 17 SDK, syscall-denial, malformed input,
partial-I/O, trailing/EOF, flood and timeout controls. Interactive flood was
rejected as malformed protocol; the exact 4 MiB file-output bound was tested
separately. No new syscall, mount, network access or dependency was introduced.

All **72 successfully compiled mutants** yield complete-observation mismatches:
missing calls, reordered arguments with preserved values, extra events, wrong
response use, a post-panic event and lost inout copyback. The latter two are
explicitly adapter faults; the first four alter emitted host-call code. No
syntax failure or crash is counted as detection. Five real fail-first cycles
cover the protocol, native execution, no-op mutation injection and evidence
accounting, including a separate regression that rejects a JSON boolean masquerading
as optimization level zero. Local raw streams, external event prefixes, compiler inputs, objects,
executables, source bindings, commands and failed attempts are retained.

The aggregate-integrated gate now also replays the protocol and deterministic
injections and rejects 22 corrupted native records. It verifies retained native
artifacts if present, but does not rerun the heavy campaigns or infer execution
on another checkout. Explicit native replay in the qualified Ubuntu environment:

```bash
python3 -B experiments/native-backend-001/test-host-native.py
python3 -B experiments/native-backend-001/test-host-mutations.py target/native-backend-001/bridge-linux/debug/anvl-native-host-bridge --native
```

Ponytail kept the experiment on the existing native compiler, call decoder,
syscall controls and source/independent checks. Shared admission, normalization,
supervision and LLVM remain correlated. The campaign is not proof of all host
programs, source host syntax, a production native backend, a second native ISA,
performance advantage or architecture approval. P03 layout and the remaining
comparison, measurement and owner obligations still block M3-GATE completion.

## Width-sensitive layout preparation

The [frozen layout contract](p03-layout-contract.json) covers nine existing
graph families at both source widths: usize identity/add/subtract, mixed and
nested tuples, declaration-order records and field projection, and three-element
usize arrays with checked indexing. Boundary values include the high bit and
maximum of usize32/usize64, carry/underflow, padding, and valid/out-of-bounds
indices. This is a fixed boundary corpus, not an exhaustive usize-domain test.

[Recorded source evidence](layout-source-results.json) contains **306** complete
graph/SSA/independent observations, **18** exact replays, **40** response
corruptions and three malformed process inputs on each of Windows and Ubuntu.
All 18 fixture, SSA and observation digests agree and are
[frozen before native layout lowering](layout-fixture-freeze.json). Exact decimal
strings in the contract become integer JSON only in Python/Rust; no binary64
conversion is allowed to round high-bit u64 values.

The small Rust driver reuses the entire existing M1F test adapter through three
hash-checked build seams. It exports the actual verified SSA; the separate Python
interpreter evaluates the same input graph and arguments. This reuse keeps
production files and historical producers untouched, but does not make their
shared graph/SSA construction or projection independent. All 23 external locked
packages match root-lock name, version, registry and checksum at capture.

Closed native admission accepts **18** qualified exports and rejects **78**
malformed variants on each host: unsupported types/attributes, ownership,
dominance, checked edges, source identity, record shape/order and index typing.
Twelve independent layout-arithmetic checks cover size, alignment and offsets.
These calculate native expectations; they are **not native compiler queries**.
The evidence checker rejects **24** corrupted records, including booleans posing
as integer counts, and checks retained receipts when present. Missing scratch
never means fresh execution. The aggregate gate includes `check-layout-bridge.ps1`.

Five actual fail-first cycles cover Rust export, independent response checking,
SSA admission/layout arithmetic, record accounting and a review-found usize
constant width mismatch. The extra producer-format controls accept four explicit
zero/max-width constants and reject twelve missing/wrong-width/type/range
variants per host; they are not additional frozen graph corpus cases. A separate implementation
attempt failed Rust compilation on a u16/u8 width comparison; its receipt is
retained, not counted as a semantic red test. No public ABI, source semantics,
platform tier, dependency or release gate was added by this experiment.

The source-only preparation above is preserved at its original inputs. The
subsequent native checkpoint follows; production representation remains unapproved.

## Actual width-sensitive native layout

The [pre-implementation plan](layout-native-plan.json) and
[native evidence](layout-native-results.json) qualify real typed memory storage
for these graph families through MLIR/LLVM, direct LLVM and GCC C, at O0/O2 and
both source usize widths. All actual executions use x86-64 Linux; usize32 is
not evidence of an i386 ABI. A separate output tag preserves the full usize64
high bit. Scalar-leaf copying excludes padding from observations, and checked
index loads occur only on the validated in-range path.

- **108 binaries / 1836 complete observations** match independent expectations.
  Data and query modes use **216 processes**. All 108 compiler-query frames
  match independent size/alignment/offset calculations: 36 empty inventories,
  72 nonempty frames and **84 aggregate records**.
- **108 compiled, normal-exit faults** receive exactly the preregistered credit:
  **78** complete-observation mismatches, **12** wire rejections and **18**
  layout-query mismatches. Syntax failure, crash and timeout receive no credit.
  Query faults deliberately preserve values; value comparison alone misses them.
  The padding-leak control writes a reserved wire word, not indeterminate padding.
- **20** SDK, containment, scalar-range and partial/overlong-I/O controls pass.
  Frozen source/SSA, producer, compiler-input, object, executable, runner and
  command hashes bind the retained artifacts. All campaign pins match afterward.
- Windows and Ubuntu each pass two codec/emission tests, 54 deterministic
  mutation-text pairs and **31** corrupted-record controls. Emission hashes match
  across hosts. Record replay recomputes complete observations and aggregate
  inventories from the frozen graphs, then checks retained bytes when present;
  missing scratch is historical evidence, never fresh native execution.

Five actual fail-first cycles cover codec, emission, native runner, no-op fault
injection and record admission. One evidence-checker implementation attempt
failed on the layout freeze's producer-field spelling, then passed after repair;
this was not a compiled-language failure or extra TDD credit. Both implemented
native campaigns completed on their first attempt. Receipts remain in results.json.

The ponytail skill kept this on the existing compiler/containment controller,
hash-guarded runner and standard library. The common memory-backed emitter,
admission and transport are correlated, and the LLVM routes share a backend.
Independent expectations and targeted faults do not prove all programs or a
compiler theorem. Natural private layout and entry-owned locals are a reversible
probe contract, not evidence of optimal memory use or a production ABI choice.
P04–P08 remainder, measured costs, eight-candidate comparison, recommendation,
ordered M3 slices and owner Decision 0044 remain required.
