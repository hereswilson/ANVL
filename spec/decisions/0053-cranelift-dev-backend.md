# Decision 0053: Provisional Cranelift dev backend and execution boundary

- Status: accepted; B1's backend selection remains provisional until its safety gate passes
- Date: 2026-10-18
- Owner: Wilson (hereswilson)

Owner sign-off: Wilson's message in the coding-agent conversation, headed
"Owner decisions, 2026-10-18. Approved as written in the 'ANVL dev backend
decision' brief", explicitly approves B1–B6 and requests this accepted record
for B1–B3, B5 and B6. The same message requires a proposed shared-lowering
decision and another owner sign-off before implementation. This record does
not promote the shared-lowering design or claim backend qualification.

## Accepted choices

**B1. Dev backend.** Use **Cranelift 0.135.12**, exactly pinned, to compile
verified Core SSA through the shared lowering once that design is accepted.
This selection is **provisional** until the safety gate below passes. A
benchmark, existing Wasmtime dependency or successful object link does not
satisfy the gate and does not make this the default execution path.

On 2026-12-12 Wilson approved updating the backend pin from 0.135.5 to
0.135.11 with the Wasmtime 48.0.11 security update. The safety gate and
execution defaults are unchanged.

On 2026-12-24 Wilson approved updating the backend pin from 0.135.11 to
0.135.12 alongside the Wasmtime 48.0.12 security update (RUSTSEC-2026-0691,
RUSTSEC-2026-0692 and RUSTSEC-2026-0693). This does not change the safety
gate or execution defaults.

**B2. Dev optimization.** Cranelift `speed` is the default optimization level.
Expose `none` behind an explicit flag. Neither choice changes checking,
arithmetic overflow behavior, contracts, effects or panic semantics. E6's
power-of-two peephole result is not a general justification for `none`.

**B3. Compile and run boundary.** Cranelift compiles inside the compiler and
produces object files. Link them with **lld**, then run programs as their own
processes. Generated code must never be loaded into the compiler process.
This does not grant new file, network or process authority to ANVL programs;
native execution still needs the declared runtime and resource boundary.

**B5. Debug information.** Initial dev builds provide line tables only.
Windows PDB support follows later with the LLVM debug work in M3-005 and
M3-006. Line tables and unwind tables are separate obligations; postponing
PDB does not postpone unwind information or panic/source attribution.

**B6. Order.** Front-end speed work is done. Next comes the shared lowering,
then Cranelift, then the code cache. The owner requires these separate
implementation go-aheads after reviewing the proposed lowering:

1. Implement the shared lowering, its verifier, and interpretation comparison
   with the SSA interpreter.
2. Implement Cranelift dev code generation: COFF and ELF through the object
   crate, unwind tables enabled, Cranelift's verifier enabled in CI and disabled
   in dev, and lld against a pinned C runtime. Native execution in `anvl run`
   and tests is opt-in through a flag; the interpreters remain the default
   until the next safety gate passes (B1). Decision 0054's native execution
   contract must be implemented and qualified for this step.
3. Discharge the safety gate and measure compile, link and runtime costs on
   the laptop before the backend becomes the default.
4. Implement per-machine code caching and lazy generation under Decision
   0052 P1/P2, including recompute-and-compare from the start. Only CI writes
   the shared CI cache.
5. Move the LLVM release backend onto the shared lowering, then implement
   Windows debug information under M3-005 and M3-006.

## Safety gate and retained contracts

The seven hard constraints recorded as unknown for standalone Cranelift in
`experiments/native-backend-001/closeout/comparison.json` must be discharged
on that experiment's differential corpora:

- `verified-ssa`;
- `complete-observations`;
- `no-source-ub-leakage`;
- `explicit-target-sdk`;
- `conservative-attributes`;
- `bounded-authority-resources`;
- `pinned-replay`.

Unknown is not a pass. Upstream verification and E6's synthetic kernels do
not supply ANVL-specific evidence for these obligations. Keep the reference
and SSA interpreters, exact observations and mismatch regressions available.

Decisions 0050 G4 and 0052 remain binding: modes cannot disagree on accepted
programs, diagnostics, results, panic kinds, effects, failing checks or checked
contracts. The existing exceptions are stack depth, memory use and timing.
SHA-256 semantic identities and canonical transcripts remain unchanged.

B4's detailed design and full amendment to Decision 0044 are recorded in
[Decision 0054](0054-shared-native-lowering.md), accepted after the owner's
D1–D3 decisions on 2026-10-21. Its revision still goes to Claude for checking
before implementation; each phase needs the separate owner go-ahead. The
0050 G5 amendment requires body sharing before default dev-backend adoption.
This acceptance is not an implementation, stable ABI, new native target tier,
or completed safety/debug/containment claim.
