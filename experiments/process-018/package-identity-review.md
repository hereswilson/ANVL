# B9 packages, identity and migration review

PROCESS-018, 2026-09-29. **Status: finite B9 review complete; development gates remain.**
This finite review covers F18/F31/F32 and P05/P07 at B9, with B4/B7/B8/B10
interactions. No new package manager, migration engine or source semantics.

## Current contracts and evidence

[Decision0016](../../spec/decisions/0016-layered-module-package-frontier.md)
separates namespaces, interfaces, exact package selection/authority and hermetic
execution. The current resolver keys modules by package instance and local path;
ambiguous cross-package lookup rejects. Explicit aliases, solver policy and
registry remain M7 work, not inferred from string-valued instance labels.
[Decision0020](../../spec/decisions/0020-layered-obligations-and-dual-semantic-identity.md)
separates exact subjects, interfaces, lineage and approval.
[Decision0047](../../spec/decisions/0047-complete-nominal-identity-and-admission.md)
binds checked nominal contexts to source and target. Public nominal export is
still unsupported; a single-source compiler fixture is not a two-package ABI.

Primary sources accessed2026-09-29, selected sections of rolling documentation
unless versioned below. No external tool installation or ecosystem benchmark:

| Mechanism/source | Benefit and contrary boundary | ANVL consequence |
| --- | --- | --- |
| [Cargo build flags](https://doc.rust-lang.org/cargo/commands/cargo-build.html) and [build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html) | Frozen combines locked resolution and offline operation; scripts are executables with persistent output directories and host/target distinctions. These flags alone do not establish sandboxing or bit-reproducibility. | Preserve separate selection/fetch/build; pin tools and declare generator inputs; do not describe this offline Rust build as hermetic certification. |
| [Cargo resolver](https://doc.rust-lang.org/cargo/reference/resolver.html) versus [Go modules/MVS](https://go.dev/ref/mod#minimal-version-selection) | Cargo constraint unification/backtracking and Go highest-required minimum selection serve different version contracts. Go avoids changes merely because a newer release appears; dependency upgrades/downgrades can change the transitive graph. | No winner from timing unlike contracts. M7 needs conflicts, multiple versions, security withdrawal, offline availability, churn and explanations on a frozen real corpus. |
| [Bazel remote caching](https://bazel.build/remote/caching) | Action caches reuse work, but undeclared external tools, environmental differences and input changes during builds can invalidate assumptions; cache writers are a trust boundary. | Exact semantic identity is only one input to an artifact key. Toolchain, target/configuration, full inputs, output integrity and current authority still matter. |
| [Unison upgrade workflow](https://www.unison-lang.org/docs/usage-topics/workflow-how-tos/update-dependency-lib-install/) | Side-by-side versions and temporary upgrade branches make repair/backout explicit; conflicts still need correction before merging. | Adopt staged proposal/validation/approval/rollback as a workflow hypothesis, not automatic behavioral compatibility or external-effect reversal. |
| [SLSA v1.2 threats](https://slsa.dev/spec/v1.2/threats-overview) | Source/build integrity and provenance address tampering, not every threat or a malicious producer's intended behavior. | Provenance is complementary to semantic tests and capability review, not a correctness certificate. |
| [TUF specification](https://theupdateframework.github.io/specification/latest/) | Signed roles, version/expiry and trusted metadata defend distribution against substitution, rollback and freeze threats. Targets remain opaque files. | A locally chosen rollback must not disable update-freshness defenses; old code needs current authorization. Registry policy is not implemented here. |
| [Wheeler DDC](https://dwheeler.com/trusting-trust/) | Diverse double-compiling can establish executable/source correspondence under explicit trusted-tool and environmental assumptions; diversity must be real. | M5 bootstrap evidence must distinguish same-tool reproducibility, source behavior and diverse correspondence. Rust self-rebuild or two LLVM frontends alone is not DDC. |

Historical lineage: Oberon's explicit module boundaries, ML interfaces,
content-addressed builds and Unison complement rather than replace accepted ANVL
identity. Reuse [Oberon](../../research/languages/oberon.md),
[OCaml](../../research/languages/ocaml.md), [Unison](../../research/languages/unison.md)
and RI-HYPERTEXT-PROVENANCE/HC-ASSUMPTION-MAINTENANCE.
The attempted Unison dependencies/upgrading and Dune explanation/locking URLs
failed to load; Unison's canonical workflow above was retrieved. No new Dune
claim is based on the failed URL.

## Frozen executable comparison

Question: can public-interface identity safely stand in for exact executable
identity during an update, and what harmless invalidation can exact semantic
subjects avoid compared with raw source bytes?

Use current ANVL compiler and reference interpreter, not invented compiler output.
Eight snapshots: baseline private helper returning1, trivia, renamed helper,
same-signature helper returning2, rollback to baseline, unused helper added,
32-to64-bit target change, and public return width u8-to-u16.
Literal expected outcomes are1 except changed behavior2; signature change returns
u16(1). Each fresh execution must complete without failure, host/allocation events
or inout outputs. Compare four bounded research cache policies: always rebuild,
raw source+target, public interface+target (deliberately suspect control), and
entry semantic subject+target. Cache stores complete observed return values.
All fixtures are compiled fresh before simulating hits, so hit counts are *not*
measured speedups or a production persistent cache. Compiler/toolchain is fixed;
a real action key also needs all other declared inputs and trust policy.

TDD: key selection starts unimplemented; literal equality/difference and full
history expectations must fail behaviorally, then pass. Compare every cached
result to the independent literal outcome as well as the fresh execution.
A cfg fault replaces semantic key with interface key; an independent cfg fault
substitutes1 for observed u8 returns. Classify intended assertion failures.
No failures from compiler setup count as killed behavioral faults.

Bounds: eight snapshots, four policies, <=65536 source bytes (compiler admission),
one offline Cargo library build, one Rust test binary plus two fault variants and
one report binary; each execution60s, each compilation180s; output131072bytes.
No network/package fetch, remote writes or production changes. Record key
hit/miss/wrong counts and identity equality; no artificial cache microbenchmark.
If a proposed identity relation is false, retain it and revise the recommendation,
not compiler behavior. Stop on unexpected semantic mismatch.

Replay current module key/ambiguity, source/target binding and grant revocation
checks independently. Existing dated dependency-upgrade evidence is reconciled,
not rerun or treated as today's supply-chain/OS qualification.
A real two-package separately compiled upgrade, package resolver, clean artifact
rebuild, unsupported foreign translation and durable rollback remain explicit
consumer experiments with owners/gates in the final handoff.

### Prerun fixture correction (before key implementation)

The first setup used invalid suffixed literal spelling and omitted the public
effect clause; it rejected before any key test. After correcting those fixtures,
the u16 signature fixture exposed the documented current executable-subset limit
(supported unsigned source returns are u8/u32/u64/usize, not u16). Preserve both
setup failures, use u32 for the eight-snapshot comparison, and retain a separate
u16 unsupported-signature rejection test. Neither failure is a behavioral red or
reason to extend compiler semantics in this research task.

## Results and B9 disposition

**Finite B9 review complete.** [Probe source](package-identity.rs) and
[raw commands/results](package-identity-results.txt) retain the two setup failures,
genuine behavioral red (two pass/three unimplemented-key failures), five green
checks, two classified fault runs and six existing boundary replays.
Final source SHA256 is
`db90a7bc9764af76190aedc9314ac9becbd5f17990974a118ec38c6e87b065f0`;
initial preregistration hash is
`56cf9faa30ad83a2353942772f2d5cf876ea9a6e41a97f8cab31c1a3a43f40f2`.
The u32 correction above was made before key implementation; no compiler change.

| Policy, same eight snapshots | Hits | Misses | Wrong returned values |
| --- | --- | --- | --- |
| Always cold | 0 | 8 | 0 |
| Raw source + target | 1 | 7 | 0 |
| Public interface + target | 5 | 3 | 1 |
| Entry subject + target | 3 | 5 | 0 |

The interface control incorrectly returned1 for the updated helper returning2.
Entry identity includes the changed dependency and distinguishes helper renaming,
while trivia and the unused helper leave this entry's subject unchanged. Rollback
restores its old subject and observed answer. u32 return changes public interface
and subject. For this target-independent u8 code, the raw subject is identical
at W32/W64; explicit target binding in every reuse key remains necessary.

These are32 policy/snapshot decisions over eight separately compiled source
snapshots, not32 independent compiler programs, a cache speedup, or a claim that
entry identity suffices for a whole artifact. Future action keys need toolchain,
compiler configuration, complete transitive inputs and generated outputs.
Even unchanged reachable behavior does not waive full source checking, resource
admission, debug/provenance requirements or unused-code errors. Whole-package
identity may intentionally invalidate more than this one callable subject.

Replacing the subject key with interface identity causes exactly three test
failures (rename, wrong history and changed-behavior separation); literal execution
and unsupported-signature checks still pass. Replacing observed u8 answers with1
causes exactly three failures (literal answer, history and behavioral difference);
identity relations and the unsupported-signature check still pass. These faults
alter the experimental consumer, not the ANVL compiler; they demonstrate useful
oracles, not complete mutation coverage or compiler soundness.

The six exact replays passed: package-instance/local-path disambiguation, rejection
of foreign source/target facts, private-body versus public-effect interface
identity, recursive nominal identity separation, mutated/revoked approval rejection,
and rejection of old approvals after a trusted host epoch change. They connect
current components; there is still no integrated package upgrade transaction.
Literal source outcomes distinguish behavior independently of hash comparison.
Service grants remain checked separately; the witness never invents permission.

### Historical evidence reconciliation

The [September4 upgrade checkpoint](../dependency-upgrade-001/README.md) does
include Wasmi2.0.0, not only the original Decision0042 Wasmi1.1.0 campaign.
At revision5f67683 it records48 contained Windows/WSL observations, a successful
two-builder/four-crossing artifact check and24 ARM64 containment observations.
This is later, relevant upgrade evidence. It remains dated to that exact closure,
not a new check of today's dirty worktree, OS, advisory database, GitHub settings
or all transitive dependencies. [B7's current protocol-only tests](host-boundary-review.md)
do not substitute for that platform campaign. Nothing is rescored or erased.

[Implementation migration lessons](migration-lessons.md) supply genuine contrary
examples: incremental and whole-port strategies can each fit a project; Go can
fit a graph-heavy faithful port while Rust fits embedding/lifetime requirements.
Those author reports are not causal language rankings. ANVL's long-term bootstrap
direction stays Decision0046; M5 must earn stage convergence and independent
correspondence. There is no reason to rewrite the bootstrap now.

### Prioritized development handoff

All rows reuse existing feature/batch owners; this is not another feature queue.
Research closure does not waive these development gates.

| Priority / disposition | Owner, dependency and latest safe point | Acceptance probe | Approval and reopen trigger |
| --- | --- | --- | --- |
| Now: reuse exact subject/interface/authority separation; decline interface-only executable reuse | B9/B8, Decisions0016/0020/0047, before any M4 persistent action cache | Carry eight-snapshot literals and source/target mismatch controls; add full action inputs, wrong output, compiler/configuration change, missing input and interrupted publication; independent cold build must agree | Cache policy/schema needs its existing gate; reopen on stale acceptance, needless invalidation affecting real work or missing action input |
| Retain finite explicit modules; implement package orchestration only with consumers | B9/B4, F18/F31, M7 before registry/alias/public-type freeze; two actual packages and two consumers | Side-by-side incompatible versions, renamed consumer alias, ambiguous/missing dependency, escaped dependency types, private representation and independent provider extensions; valid clients preserved, undeclared imports reject | New syntax/public export/package policy needs approval; reopen when real reuse is blocked, not because strings already resemble versions |
| Defer solver selection; keep exact locked build closure | B9, M7 after frozen real package/version corpus and solver contract | Compare MVS-style minimum contracts against constraint/backtracking policy honestly: conflict, yanked/security-withdrawn version, multiple versions, offline missing input, upgrade/downgrade churn, explanation and bounded solver cost | Owner chooses policy before registry publication; reopen for actual unsatisfied dependency needs; no source-level solver winner from this witness |
| Library/manual adapter first; bounded generation only for repeated need | B9/B6/B7, M4 build actions and actual schema/FFI consumer | Independent generated bytes/layout, declared tool/env/negative-lookup inputs, host versus target, clean/offline rebuild, denied network/file access, resource exhaustion and partial output; compare full repair/compile/runtime cost | New generator/dependency/capability needs approval; reopen on measured repetition or bottleneck. Cargo offline is not a sandbox |
| Reuse staged upgrade/receipt workflow; do not equate rollback with reversed effects | B9/B8/B7, M4/M7 and current service limits, before durable package update | Actual two-version package update/backout, crash between stages, stale/partial receipt, revoked grant, changed trust epoch and irreversible external effect; preserve old artifact without replaying expired authority | Durable transaction/authority schema requires approval; reopen on first real update consumer or failed recovery. TUF freshness is separate from authorized local backout |
| Interop first for migration; defer common migration IR until two real adapters justify it | P05/P07, B9/B2/B6, MIG0 graph freeze; named foreign corpus and explicit semantic subset | Source-specific adapter versus shared checked representation on identical rounding/overflow/Unicode/cleanup/concurrency/FFI cases; unsupported input must reject or retain an explicit external seam, never silently translate; compare end-to-end observations and review cost | Foreign semantic contract/public IR/dependency needs approval; reopen on repeated adapter work or demonstrated lost semantics. u16 rejection here is ANVL-subset evidence, not foreign-translation validation |
| Reuse provenance and update-security standards at their proper layers | B9/B7, M7 distribution and RELEASE-001; trust roots, update policy and artifact manifest | Tampered/swapped artifact, stale/frozen/mixed metadata, revoked signer, compromised cache writer and valid-but-behaviorally-wrong package; current semantic/grant checks plus real verifier/containment qualification | Signing/registry/trust changes require approval; reopen on distribution or dependency closure change. No SLSA/TUF certification or fresh advisory claim |
| Preserve Rust bootstrap; defer diverse correspondence until compiler stages exist | B9/B10, M5 under Decision0046, pinned stage sources/tools/platform and supported semantics | Stage convergence and independent behavior/layout corpus; then diverse double-compilation with stated trust assumptions, deliberately altered source/binary and reproducibility causes classified separately | Bootstrap/tool/dependency changes use existing gate; reopen at self-hosting readiness or a concrete portability/embedding shortfall. Same-tool rebuild is not DDC |

The proof obligations also cover historical language lessons without adding their
syntax wholesale: Oberon modules, ML interfaces, Unison lineage/repair, COBOL
representation and Racket/Zig staging have different contracts and costs. Keep
domain/interop libraries as alternatives to core features. No public syntax,
solver, package identity, signing policy or authority change is proposed now.
C3 is8/10 (B2 through B9); B1/B10 and final C5 remain open.
