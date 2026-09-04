# M2-006 native second-ISA portability proposal

Status: repository-owner decision required. This is a pre-authority research
and preregistration record. It has not created a remote repository, used an
external credential, consumed Actions minutes, executed ARM64 hardware, or
raised a portability claim.

The owner has selected a **private** repository. That visibility is fixed in
this proposal; it is not treated as approval of the remaining decision.

## Proposed Decision 0043

Adopt candidate C06: use GitHub's standard `ubuntu-24.04` x86-64 and
`ubuntu-24.04-arm` ARM64 hosted runners to produce a bounded two-builder,
two-host M2 portability crossing matrix for one immutable private-repository
revision. Start with one manual workflow. Do not add automatic pull-request or
push execution until the first campaign passes and the owner separately
accepts its recurring private Actions-minute policy.

ARM64 is the **build and runtime host** in this decision. The emitted target
remains Decision 0040's exact Core-Wasm and Component profiles. Passing this
work does not create an ANVL native AArch64 target, which remains M3 work.

The GitHub runner is a provider-operated virtualized machine executing an
ARM64 toolchain. Treat its official runner definition and the run-bound
architecture/environment manifest as external native-hardware evidence for the
bounded portability-correctness claim. Do not describe the runner as owned,
dedicated, bare metal, independently audited, or representative of a stable
microarchitecture.

## Why this is the bounded best choice

WSL and QEMU are useful preparation but remain on the owner's x86-64 machine.
An OCI Ampere VM adds an account and manual provisioning; AWS Graviton or bare
metal adds spending; buying or borrowing an ARM board adds coordination and
maintenance. Those options become appropriate if GitHub cannot run the exact
campaign or when representative physical performance is actually needed.

GitHub already supplies a maintained Ubuntu 24.04 ARM64 label, the required
Rust/Python/PowerShell/Node tool families, private-repository standard-runner
support, immutable commit identity, minimal workflow permissions, and durable
run identity. The selected approach has less setup and more repeatability than
a one-off cloud shell while still changing the host machine and ISA.

The cost is opacity and noise: GitHub controls the physical server, VM image,
CPU allocation, and neighboring workloads. Therefore the experiment may prove
native ARM64 correctness and portable artifact crossing, but it may report
timing only as per-run engineering telemetry. It must not rank ARM against x86
or establish bare-metal performance.

## Exact crossing contract

Both jobs check out the same immutable commit with persisted credentials
disabled and build with the repository's exact lock and toolchain policy. Each
builder produces:

1. the semantic Core-Wasm subject;
2. the bounded Component projection;
3. the relevant target/profile/envelope manifests;
4. native host tools and worker identity;
5. complete oracle observations; and
6. one normalized environment/provenance manifest.

Artifacts are addressed by SHA-256 and exchanged between jobs. The counted
matrix is:

| Builder | x86-64 runtime host | ARM64 runtime host |
| --- | --- | --- |
| x86-64 | required | required |
| ARM64 | required | required |

The semantic Core-Wasm bytes emitted from the same verified SSA input must be
byte-identical. Host/environment provenance is expected to differ and is
compared as structured metadata rather than incorrectly forced into the
semantic subject. Both builders and both hosts bind the same source, semantic
graph, Core SSA, target, profile, capability, resource, lockfile, specification
graph, and rule-set identities.

Every complete supported observation compares return value or full
`PanicInfo`, ordered committed host-effect prefix, `inout` outputs, and explicit
fallible-allocation result across the source interpreter, independent Python
model, Core SSA interpreter, Wasmtime 48.0.1, and eager extra-checks Wasmi
1.1.0. Component execution through pinned Wasmtime also runs on ARM64. A
mismatch blocks completion and becomes a minimized permanent regression.

## Native ARM evidence

The ARM job must record and mutually check the GitHub runner architecture,
`uname -m`, Rust host triple, ELF architecture of native host binaries, runner
image/version, kernel, disclosed CPU model, virtualization, and binfmt state.
An x86-64 binary launched through QEMU, cross-compilation without execution, or
architecture metadata without successful native compilation and execution
cannot pass.

This record identifies repository owner `hereswilson` as the GitHub external
account owner and workflow authorizer. The named physical-hardware operator is
the GitHub Actions hosted runner service, bound through GitHub's official ARM64
runner definition and the immutable workflow-run artifact. The implementing
agent is neither attestor and cannot replace the remote run.

## Private repository and supply-chain policy

The workflow receives only `contents: read`, consumes no repository secrets,
persists no checkout credential, and pins every action to a reviewed full
commit SHA. It sets a bounded timeout and initially runs only through
`workflow_dispatch`. No larger runner, paid overage, cloud provider, or
Enterprise feature is authorized.

GitHub's signed artifact-attestation feature is unavailable to ordinary
private repositories below Enterprise Cloud. This decision does not purchase
Enterprise and does not fabricate an attestation. Instead, each run records
the immutable commit and run identity, builder/environment details, exact
inputs, subject digests, output digests, action pins, and cross-job verification
under a SLSA-shaped local record. Workflow artifacts support transport and
debugging; normalized evidence and hashes are downloaded, independently
checked, and committed so their truth does not depend only on expiring logs.

The repository itself must be created private under `hereswilson`; the current
checkout has no remote. The unrelated untracked PDF is outside every allowed
path and must never be committed or uploaded. Before remote creation, the
completed M2-002 through M2-005 work needs one reviewed bounded commit so the
run can name a stable revision.

## Containment and claim decomposition

The ARM64 campaign must attempt M2-005's exact Linux bubblewrap plus
systemd/cgroup-v2 restricted-host path. Missing provider support fails that
subclaim closed; the workflow must never omit, relax, or emulate a required
mechanism and then report containment success.

Portable semantic/runtime evidence and restricted-host containment evidence
remain separate fields. If the semantic/runtime crossing matrix passes but the
hosted VM blocks a required containment primitive, M2-006 remains incomplete
for an ARM restricted-host claim and reports the exact gap. The owner may then
approve the preregistered OCI Ampere fallback. Existing x86-64 M2-005 evidence
is not weakened or reinterpreted.

## Measurement contract

Record repeated cold build, emission, validation, engine setup, invocation,
memory, size, and workflow-duration distributions using the hierarchy and
stopping rules in the preregistration. Preserve raw observations and summarize
sample count, median, spread, and extrema separately per runner and engine.

These virtualized measurements answer only whether the exact workload fits the
approved resource and job ceilings and where engineering time is going. They
do not establish stable processor performance, comparative language speed, or
the trigger for a public LLVM/MLIR superiority claim. Representative hardware
performance remains a later physical-device or bare-metal gate.

## TDD and stopping rules

Implementation begins with failing controller tests for false ARM identity,
emulation, commit drift, stale inputs, artifact substitution, incomplete matrix
cells, reduced observations, native-endian or pointer-width leakage, moving
action tags, excessive permissions, missing containment, and false performance
or attestation claims. Land only the minimum controller and workflow needed to
make those cases pass, reusing the existing M2 emitters and runners.

Stop without raising a limit, weakening a policy, changing an engine, spending
money, or expanding the claim if any architecture identity, build, artifact,
oracle, resource, containment, permission, provenance, or cost gate fails.

## Passing claim and exclusions

Passing establishes only this claim:

> The approved bounded ANVL M2 portable artifacts and compiler/runtime path
> reproduce on a separate provider-operated virtualized ARM64 Linux host and
> agree across the preregistered two-builder/two-host matrix.

It does not establish bare-metal or microarchitecture performance, a native
ARM backend, complete-language conformance, every ARM device, stable Tier-1
host support, production security, hard real time, side-channel resistance,
safety or flight qualification, certification, public-release readiness, or an
independent Component engine. RELEASE-001 remains the public-release review
gate.

## Approval requested

Approve proposed Decision 0043 exactly as written. Approval authorizes the
minimal TDD controller, the private GitHub repository under `hereswilson`, one
private manual standard-runner x86-64/ARM64 workflow, use of available included
Actions minutes, remote artifact transfer, and the bounded claim if every gate
passes. It does not authorize making the repository public, paid overage,
larger runners, Enterprise Cloud, another provider account, automatic recurring
runs, a commit or push beyond the reviewed M2/M2-006 scope, or any excluded
claim. Exact owner approval is required before those actions begin.
