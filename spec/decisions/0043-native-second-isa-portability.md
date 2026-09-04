# Decision 0043: Native second-ISA portability campaign

- Status: accepted
- Date: 2026-09-04
- Owner: hereswilson
- Milestone: M2-006

## Decision

Adopt C06: use standard GitHub-hosted `ubuntu-24.04` x86-64 and
`ubuntu-24.04-arm` ARM64 virtual machines to run one initially manual,
private-repository, two-builder/two-host crossing campaign for the exact bounded
M2 Core-Wasm and Component profiles.

The accepted contract is the unchanged proposal at
`experiments/portable-hardware-001/proposal.md`, SHA-256
`71ffe80f658a3f2eeafed8255984b9c5a210529cc4039b605736a61a6195f2be`.

ARM64 is a compiler/runtime host in this decision. The emitted target remains
the accepted WebAssembly profile; native AArch64 code generation remains M3.
The hosted VM may establish native second-ISA correctness but not bare-metal,
stable microarchitecture, comparative-performance, hard-real-time, safety,
flight, certification, or public-release claims.

## Required boundaries

The repository remains private under `hereswilson`. The first workflow is
manual, uses only standard runners and available included minutes, has a strict
timeout, receives `contents: read`, consumes no secrets, persists no checkout
credential, and pins every action to a reviewed full commit SHA. Paid overage,
larger runners, Enterprise Cloud, another provider account, automatic recurring
runs, and public visibility require later approval.

Both builders bind one immutable commit and exchange digest-addressed portable
subjects. All four builder/runtime-host cells must agree across the source,
independent, SSA, Wasmtime, and Wasmi oracles. Semantic output bytes must match;
deliberately host-bearing provenance is compared structurally. Any mismatch or
emulated counted path blocks completion and becomes a minimized regression.

Private repositories below Enterprise cannot rely on GitHub artifact
attestations. The campaign instead binds exact run, builder, input, dependency,
subject, output and action identities, verifies downloaded artifacts, and
commits normalized evidence so expiring logs are not the only record.

The exact bubblewrap plus systemd/cgroup-v2 restricted-host policy is attempted
on ARM64 and reported separately. Missing enforcement fails the ARM containment
subclaim closed; portable semantic success cannot weaken or imply containment.
Hosted-runner measurements are diagnostic headroom distributions only.

## Migration and rollback

The controller and workflow do not define ANVL semantics and may be removed
without changing existing artifacts. If hosted ARM64 cannot satisfy native
execution or the required bounded campaign, preserve the failures and return
for approval of the preregistered OCI Ampere fallback. A later owned, borrowed,
or bare-metal ARM host is required before representative hardware-performance
claims.

Repository owner `hereswilson` approved on 2026-09-04 with "Ok I approve" in
response to the explicit Decision 0043 decision, alternatives, research and
tradeoff review.
