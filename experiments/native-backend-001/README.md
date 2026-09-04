# Native backend architecture gate

Status: M3-GATE in progress; comparison protocol frozen, not architecture-approved.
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

Next: finish the actual code-seam audit and primary-source review; acquire and
verify a pinned task-local toolchain; freeze detailed semantic fixtures; add
fail-first lowering/validation probes; measure and compare; draft the owner
decision and ordered M3 tasks. The full native-gate completion checker and
architecture proposal are still pending. RELEASE-001 is unchanged.

## Initial findings, not the completed research review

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
trust assumptions and warnings. Nothing was installed globally or executed.
The complete archive plus expanded contents would exceed the frozen scratch
budget, so extraction must select the required tools. License files, executable
hashes, runtime closure and native compatibility remain explicit work.

The reusable seams identified so far are the checked-source elaborator,
Core SSA verifier/interpreter, independent Python model and mechanized bridge,
portable artifact binding helpers, and existing target/profile authority.
Their exact native applicability still needs code-level review. Remote M2
evidence establishes a bounded Wasm host crossing, not a native SDK or ABI.
