# Dependency requalification before M3

Status: completed dependency-requalification checkpoint, 2026-09-04. Owner
request: complete M3-GATE after upgrade validation.
Task: `UPGRADE-001`. Starting implementation revision:
`5f676832363f674f7521ef8674cf125d3634f9a8`.

This report preserves that revision's qualification and then-current next steps.
"Current", "fresh", and "M3-GATE may now start" below refer to that checkpoint,
not today's working tree, advisory database, GitHub settings or task status.
Use the [task record](../../tasks/UPGRADE-001.json) for this completed scope and
the [design handbook](../../DESIGN.md) for current work. Later input changes need
their own qualification; no historical observation below has been rescored.

The changes are checkout 7.0.1, serde 1.0.229, base64 0.23.1 and Wasmi 2.0.0.
The lockfile is exact; Wasmtime remains 48.0.1. Earlier M2 performance,
containment, advisory and ARM64 measurements remain historical, not results
for these new versions.

The current [results](results.json) retain both platforms' test logs, the fresh
advisory report and all 48 contained observations. Host/service tests pass
38/38 on each platform and both upgraded engines pass the retained compiler
corpus. The maximum-profile observations remain below 1 second and 128 MiB.
The fresh RustSec scan reports no vulnerabilities or warnings. These are
bounded engineering results, not a security certification.

The private repository and $0 stop-usage Actions budget were verified without
changing billing settings. After the owner's explicit approval, `5f67683` was
pushed to private main. [Run 33912249576](https://github.com/hereswilson/ANVL/actions/runs/33912249576)
failed at startup with zero jobs because GitHub's selected-action allowlist
still contains checkout's old SHA. No runtime or platform result is claimed.
The owner subsequently approved replacing only the exact checkout SHA while
retaining all other restrictions. A pre-dispatch guard caught GitHub enabling
the broad GitHub-owned-action allowance when selected mode was set; no jobs
were dispatched by that attempt. Both blanket allowances were restored to
false and the exact three pins and full-SHA enforcement were verified before
[retry 33913244971](https://github.com/hereswilson/ANVL/actions/runs/33913244971).
That run passed at `5f67683` in 672 seconds. Local verification checked all
eight ZIP digests and lengths, rederived both native builds, checked all four
crossings and 24 ARM64 containment cases, and matched all 93 transported input
files inside the final verifier bundle. The [normalized remote evidence](remote-verification.json)
retains the architecture, payload, observation, resource and provider identities.
The ARM64 maximum profiles used 66 ms/5.10 MiB (Wasmtime) and 44 ms/4.43 MiB
(Wasmi), within the unchanged headroom criteria; these are not comparative
benchmarks. Actions is disabled again, ordinary CI's original workflow state
is restored, and private visibility and billing controls are unchanged.
The full repository gate passed. UPGRADE-001 is complete; M3-GATE may now start.

## Required order

1. Verify resolved features, exact inputs and fresh advisory/SBOM evidence.
2. Rerun host/service and retained compiler-corpus tests on Windows and WSL.
3. Rebuild static workers and rerun the existing 48-case contained campaign.
4. Verify private/manual-only/no-paid-overage authority and run the existing
   native two-builder/four-crossing and 24-case ARM64 containment campaign on
   one immutable upgraded revision. Retain and independently check its artifacts.
5. Close this task only after current-version evidence and repository gates pass.
6. Then activate M3-GATE: audit native prerequisites; research primary sources;
   compare MLIR/LLVM with credible simpler and first-principles alternatives;
   freeze criteria; run small TDD probes; report security, semantics, memory,
   speed, build cost, portability, debugging and AI-tooling tradeoffs; obtain
   the owner's architecture decision and define the ordered implementation tasks.

M3-GATE is architecture qualification, not production native-backend delivery.
No language semantics, public tiers, certification or superiority claims are
authorized by this goal. A missing remote credential, included-minutes check or
necessary owner decision remains an explicit unsatisfied boundary.

## Research basis for this validation

- [Cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html) and
  [feature resolution](https://doc.rust-lang.org/cargo/reference/resolver.html):
  inspect resolved features, not only direct manifest requests.
- [RustSec cargo-audit](https://github.com/rustsec/rustsec/blob/main/cargo-audit/README.md):
  record the tool and advisory-database identities and distinguish known-advisory
  scanning from a security proof. Sources inspected 2026-09-04.

Existing harnesses are reused. Validation-only work does not invent a TDD red
phase; any resulting behavior fix must add a genuine failing regression first.

## Independent remote evidence check

The local check downloads the actual ZIPs from the approved run with
`gh api repos/hereswilson/ANVL/actions/artifacts/ARTIFACT_ID/zip`, then compares
each ZIP's SHA-256 and length with GitHub's artifact metadata before extracting
it under `target/dependency-upgrade-001/remote/ARTIFACT_ID`. Binary downloads
use the WSL shell, not PowerShell's native-output text redirection.

The existing `tools/portable-hardware.ps1` helpers perform the substantive
verification: `New-AnvlBuildRecord` rehashes both sets of transported artifact
roles and checks their architecture manifests; `Test-AnvlBuildPair` compares
the semantic inputs and payloads; `Test-AnvlCrossingMatrix` checks the exact
four builder/runtime cells and their complete observation hashes. Runtime
architecture manifests and the separately reported V8 hashes are checked too.
The containment records are checked against the public host-result schema,
expected case set and result classes, worker-start/containment flags, and
unchanged maximum-profile headroom criteria. The final verifier bundle must
contain the same inputs, not merely a successful status string.

Crossing coverage is deliberately narrow: `examples/m2-arithmetic.anvl` has
an independently known result of 42. Its source and SSA interpreters, the two
Core runtimes, V8 and the typed Component agree on the complete frozen
observation. The remote harness's `independent` field denotes this fixed
known-value expectation; it does not invoke the general independent Python
abstract machine or rerun the full compiler corpus on ARM64. The broader
retained corpus is qualified separately on Windows and Ubuntu/WSL.

An initial local artifact inspection expected only one JSON file per crossing
ZIP and stopped because supporting runtime reports are included as well.
Selecting the unique `anvl-portable-cross-result/1` record by its schema fixed
the inspection; no artifact, runtime, test expectation or compiler code changed.
