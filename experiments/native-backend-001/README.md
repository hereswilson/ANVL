# Native backend architecture gate

Status: M3-GATE in progress; protocol and first source fixtures frozen,
code-seam/contract review recorded, not architecture-approved.
UPGRADE-001 completed at `a94b47d8c0f804dadd1dcab64cfd3ad30da43f66` before this
gate started. No native backend or new target support is implemented here yet.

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
No bridge or native candidate has executed those fixtures yet.

Next: finish the named paper/contract follow-ups, qualify final probe tool/SDK
inputs, implement fail-first bridge/lowering tests, and freeze the remaining
P03–P08 cases before execution. Then measure/compare and draft the owner decision
and ordered M3 tasks. The full native-gate completion checker and architecture
proposal remain pending. RELEASE-001 is unchanged.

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
and no candidate correctness or performance result exists yet.

The reusable seams identified so far are the checked-source elaborator,
Core SSA verifier/interpreter, independent Python model and mechanized bridge,
portable artifact binding helpers, and existing target/profile authority.
Their native applicability and remaining obligations are recorded in the audit.
Remote M2 evidence establishes a bounded Wasm host crossing, not a native SDK or ABI.
