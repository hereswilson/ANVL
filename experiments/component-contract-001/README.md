# M2-004 Component contract research

The owner approved [Decision 0041](../../spec/decisions/0041-bounded-typed-component-projection.md)
on 2026-09-03; the [owner-review record](owner-review.json) binds the unchanged
[proposal](proposal.md). Its pre-approval heading and six-case research results
remain historical evidence. M2-003 is complete; M2-004 is in progress and M2-005
is not complete. Approval is not implementation or performance evidence.

Read the [research and alternatives](research.json), the frozen
[six-case protocol](preregistration.json), and the [measured results](results.json).
The typed adapter fixture passes on Windows and native Ubuntu/WSL. It is not
ANVL compiler output or evidence of host/inout semantic correctness.

Reproduce using the already pinned M2 tools:

```powershell
pwsh -NoProfile -File experiments/component-contract-001/check.ps1
pwsh -NoProfile -File experiments/component-contract-001/check.ps1 -LinuxRuntime
```

Each run checks tool/protocol pins, rebuilds twice in a fresh ignored `target`
directory, validates with wasm-tools, compares complete typed values, and
requires specific engine failures. Wasmtime has 100,000 fuel, a 1s guest timeout
and a 15s outer process deadline; WASI CLI is disabled. These limits contain the
known fixture experiment, not arbitrary hostile native code. No additional
dependency or API key is needed.

The aggregate repository gate runs `check.ps1 -RecordedEvidenceOnly` offline.
It checks the exact proposal/research/fixture closure and rejects four cloned
stale, missing, incomplete or falsely completed records. It does not reclassify
the handwritten experiment as production implementation.

The optional `host-shape.wit` is a post-protocol exploratory import-shape input.
Inspect it with `wasm-tools component embed ... --dummy`, followed by
`wasm-tools component new ... -t`. Its generated dummy is not executed or counted
as a host test. The generated unbounded memory and initializer start are why the
production adapter requires explicit closure validation.

Ponytail's reuse constraint kept this study on the existing pinned tools and a
small disposable fixture. It did not remove the required production host,
checked-source inout, independent semantics, adversarial or security gates.
