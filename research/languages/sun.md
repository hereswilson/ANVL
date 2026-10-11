# Sun: focused screening and watch entry

Added 2026-10-05 at owner request. **Partial documentary review; no Sun compiler,
application, cross-target or GPU experiment executed.** This is a dated addition
to the live roster, not an expansion or completion of frozen checkpoint 021.
ANVL's language rules, support labels and LOG-005 delivery order are unchanged.

[Source-qualified record](../language-matrix/records/sun.json) owns source scope
and broad findings; [exact subfeatures](../language-matrix/details/sun.json) owns
the 21 classified questions. The [generated profile](../language-matrix/profiles/sun.md)
and [individual-feature view](../language-matrix/detail-profiles/sun.md) leave
the other questions unknown. Unknown does not mean absent or investigated.

## What is useful, and what is not established

Sun's rolling documentation describes a systems/robotics language with familiar
class syntax, move ownership, scoped access, an LLVM toolchain and bundled
libraries. Its homepage explicitly separates aspirations from current capability.
The eight sources in the record were inspected on 2026-10-05; the application
feedback has its own historical compiler versions. The website is not proven to
describe those exact builds. This screening is not an independent safety audit,
whole-language deep dive or speed/productivity comparison.

- **Ownership ergonomics:** conservative inference and scoped views can reduce
  annotations, but may reject useful programs or encourage extra copying.
  Named lifetimes are documented for relationships crossing signatures despite
  older comparison text saying they are never needed. Scalar-owner writes during
  live borrows need particular scrutiny; do not assume Rust-equivalent alias or
  thread-safety guarantees. ANVL's accepted short-lived `read`/`inout` remains
  the control, not a design to replace automatically.
- **Compiled packages:** `.moon` bundles combine code and type information with
  exact dependency identity. This is a concrete alternative for future separate
  compilation/distribution, not a universal cross-architecture binary. Compiler
  format, target/ABI, native archive versions and rebuild costs remain material.
  A matching content hash does not prove trustworthy code or compatible behavior.
- **Owned concurrency:** thread handles join on destruction; `Shared<T>` combines
  counted ownership with guarded access. Borrowed captures and owned arguments
  have different escape rules. Blocking destruction, lock order, cancellation
  and the documented 8MiB OS-thread stacks require explicit cost/progress checks.
- **Library and accelerator boundaries:** matrices expose shape/storage/view
  choices; optional GPU APIs make upload and output reuse explicit. Element
  sharing need not mean zero metadata allocation. Driver/target dependencies,
  synchronization, numeric behavior and aliasing remain part of the cost.
- **Toolchain and application feedback:** run/build/test and inspectable lowering
  are useful workflow comparators. `namo_complete` records version-bound API,
  borrow, blocked-I/O and linker friction. Its older exception-era workarounds
  must not be treated as current Result-era compiler defects without checking.

## Consumer routes and smallest discriminating checks

These extend existing comparisons; none starts another implementation or becomes
a new alpha prerequisite. Freeze exact revisions, an independent oracle, resource
bounds and stop rules in the owning consumer before running any proposed check.

| Existing owner / activation | Candidate against existing baseline | Required discriminator and measurements |
| --- | --- | --- |
| F07/F19/F20, B3/B5/B6; next callable/view/access decision in the [concurrency plan](../../experiments/memory-model-001/concurrency-comparison-plan.md) | Conservative inferred/scoped relationships versus accepted short-lived access and explicit owned values | Helper stores a callback beyond its owner; view crosses a scope; a valid two-input program is over-restricted. Independent mutation/drop traces and escaped-owner faults; count rejected valid cases, annotations, repair effort, copies, checker time and memory. Do not weaken safety to reduce annotations. |
| F20/F21/F25/F26, B5/B6; next source-task/shared-storage decision | Owned join and guarded sharing versus explicit join/cancel and ordinary synchronization | Child blocks while parent exits or holds a needed lock; failure races completion; borrowed handle escapes. Separate lifetime safety, races, cancellation request/observation and joined completion. Measure stack/heap, latency tails and cleanup; timeout is not proof of deadlock freedom. |
| F18/F31/F33, B9/B7/B10; next separate-library/packaging gate, then bounded FORGE | Typed precompiled bundles versus source builds and existing exact-identity/interface controls | Substitute same-name/layout type from another bundle, corrupt artifact, wrong target/compiler/native archive, missing dependency and interrupted download. Reject before use; compare cold/rebuild time, artifact size, duplication, offline closure and ABI costs. No new registry or source-manifest syntax selected. |
| F04/F06/F19/F33, B2/B7; next numerical application or accelerator gate | Ordinary CPU arrays versus explicit owning matrices/views and optional accelerator module | Shape/stride mismatch, expired view, overlapping input/output, transfer failure and device loss. Independent small numeric outputs and lifetime histories; measure transfers, synchronization, metadata/temporary allocation and total application time, not arithmetic alone. Hardware-free checks do not qualify hardware. |
| F32/F34, B8 plus existing [application/Performance Lab/FORGE path](../../experiments/process-018/ecosystem-validation-path.md); next delivery or upgrade checkpoint | Existing first-party workflow and version-bound feedback versus extra tooling or syntax | Tie each real friction report to exact compiler/library/target, reproduction, workaround cost and owning issue/experiment. Test tutorial source rather than copied prose where practical. Measure verified task time and repair/review burden; AI trials keep their existing authorization and independent oracles. |

Stop a candidate on contract/security failure, hidden resource costs or no
worthwhile end-to-end benefit. An inconclusive result stays inconclusive. Reopen
only for changed relevant semantics/toolchains, a new real consumer or a measured
bottleneck; do not rerun a language survey merely because another release exists.

## Watch policy

Before the relevant consumer commits to its design, check Sun's official release
and source changes for ownership/capture rules, thread cleanup, bundle identity,
target/linker support, matrices/GPU boundaries and agent-facing tooling. Reuse
unchanged evidence; record what changed, which ANVL decision it could affect,
counterevidence and the smallest next check. Marketing and AI-written summaries
are leads, not evidence. Historical application feedback retains its own version.

The owner subsequently authorized the [shared monthly language watch](watch.md),
now scheduled with Sun, Vx and Kaikai as priority comparators and a bounded
rotation through active subjects. Decision-time rechecks remain required;
coverage is reported rather than assumed exhaustive. Stable historical subjects
are reviewed at use. Actual dependency security needs separate timely handling.

## Historical Sun integration validation

The existing matrix validator accepts the 63-subject owners and reports 21 Sun
classifications plus 344 unreviewed questions; all 17 generator tests pass.
All 197 generated views pass the ordinary freshness check (61 documented and
2 partial broad reviews). The normal writer stopped at an already-current
Ada/SPARK detail page; read-only comparison proved it byte-identical. Reusing
the existing generator functions to write only the 36 remaining changed views
completed generation, skipping 161 identical files. No generator code or file
locks were changed. Seven edited source documents passed local-file link checks;
the handbook structure check resolves 201 references and 441 Markdown inputs.
These are bookkeeping checks, not source truth, feature implementation or research
completeness. No language runtime tests were run for this documentary addition.

The global design-review snapshot is still stale, as the read-only check confirms;
this pass does not claim a refreshed PROGRESS/trace/snapshot cascade. The prior
mapped-file write issue remains a separate upkeep follow-up, not permission to
clear locks or replace unrelated files.

A proposed post-checkpoint annotation in comparative-research-progress.json
could not be written. Its frozen62-subject scope, hashes and historical counters
remain unchanged; this dossier and the matrix README record the separate live
addition. Do not silently repin the old campaign or count these classifications
as independently reviewed/accepted checkpoint021 research.
