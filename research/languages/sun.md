# Sun: documentary review and watch entry

Added 2026-10-05 at owner request. **Scoped documentary review completed
2026-12-14 UTC; no compiler, application, cross-target or GPU experiment
executed.** This is a dated addition
to the live roster, not an expansion or completion of frozen checkpoint 021.
ANVL's language rules, support labels and LOG-005 delivery order are unchanged.

[Source-qualified record](../language-matrix/records/sun.json) owns source scope
and broad findings; [exact subfeatures](../language-matrix/details/sun.json) owns
the classified questions (21 on 2026-10-05, 150 on 2026-10-12, 159 on
2026-12-14). The
[generated profile](../language-matrix/profiles/sun.md) and
[individual-feature view](../language-matrix/detail-profiles/sun.md) leave the
other questions unknown. All 34 groups have scoped findings. Advanced typing
and distributed recovery remain unresolved; lifetimes do not establish proof
types, and planned middleware does not establish supervised recovery.

## What is useful, and what is not established

Sun's rolling documentation describes a systems/robotics language with familiar
class syntax, move ownership, scoped access, an LLVM toolchain and bundled
libraries. Its homepage explicitly separates aspirations from current capability.
The original eight sources were inspected on 2026-10-05 and re-read on
2026-10-12, when nineteen further documentation pages and the repository page
were added; the application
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
  borrow, blocked-I/O and linker friction. Recheck workarounds against the
  exact compiler; Sun's error model changed again after October.

## 2026-12-14 source check

At [e92b06e](https://github.com/namo-robotics/sun/tree/e92b06ee277a87f64250d2aa8d500a4c1de399a0),
the following supersede October. S29–S64 in the record link to the pinned files.
These are upstream contracts and test expectations, not local test results.

- **Failures:** `throws` permits unwinding; the compiler checks the call
  context, not a declared list of exception families. Prefix `try` is rejected.
  Checked division throws; ordinary invalid division aborts without cleanup.
  A destructor handling B while unwinding A must preserve A; letting B escape
  terminates. Use this distinction to test failure and cleanup paths, not as
  a reason to change ANVL's error model (S29–S34).
- **Access:** owning classes move when passed by value. Named lifetimes
  constrain escaping callbacks. Explicit owned captures exist despite narrower
  wording in the functions guide. Even an owned capture can bind the worker
  handle to its frame; a capture-free worker taking moved arguments can keep
  its handle in an object field. Neither rule guarantees progress (S35–S40,
  S49–S50).
- **Interfaces:** the analyzer and fixtures support one parent despite the
  roadmap. Borrowed views differ from explicitly allocated owners. An upstream
  owning upcast expects dispatch 42 plus one drop worth 100; rejecting an
  implicit construction does not disprove the explicit path. Arena storage
  is reclaimed on reset, not each drop; retaining a view blocks reset
  (S41–S45, S51).
- **Best transfer, B10:** when changing native type lowering or cache reuse,
  lower one pointer-bearing payload in two independent LLVM contexts under
  different layouts, in both orders and concurrently. Sun's fixtures expect
  16 and 8 bytes sequentially; the concurrent fixture uses one layout
  (S46–S47). Derive ANVL's own expected offsets, size and alignment first.
  Compare cold and reused lowering; deliberately reuse the first layout by
  type alone and require the test to catch it. Reject any cross-context
  object, mismatch or nondeterminism. Compare wall time and peak memory before
  keeping extra caching. Synthetic layouts do not replace target runs.
- **Package reuse, B9/B10:** a name chooses a provider; bytes identify an
  artifact; neither establishes compatibility. The driver checks imports
  before exposing scopes, including target and required capabilities. A
  different experimental compiler fingerprint alone need not reject a bundle.
  Workspace providers can override downloads; Git branches can move. A
  checksum neither pins the build environment nor authorizes build hooks
  (S52–S56). When reusing native artifacts, compare clean checks to cached
  checks: preserve name and timestamp but change the bytes, then change only
  target or runtime. Require fresh validation and the same decision as the
  clean path, including rejection of incompatible inputs. Include an unchanged
  hit and a deliberately stale result. Measure rebuild time and cache bytes.
  This does not relax ANVL’s existing SDK or exact-identity requirements.
- **Editor repair, B8:** Sun resolves rename sites and refuses certain library
  edits. Versioned diagnostics do not make the returned edits versioned
  (S57–S60). When comparing semantic rename to text replacement, hand-label a
  declaration, use and unrelated shadow. Change a second file between proposal
  and apply. Only the first two sites may change on a fresh input; a stale
  proposal must stop or be rechecked before writing anything. Track wrong
  edits, repair time and review effort, not the presence of a JSON interface.
- **Generics, F15:** Sun queues specialized bodies after preparing signatures.
  Bodies see the definition’s scope; LLVM generation consumes checked decisions
  (S61–S63). At the generics design, compare fresh and reused specialization
  with two callers shadowing a helper. For definition-site lookup, both must
  select the original helper regardless of order; changing that helper must
  invalidate both. Compare compile time, peak memory and binary size. This is
  a candidate test, not selection of an ANVL generics model.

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

See the [shared language watch](watch.md) for cadence, priority comparators
and bounded rotation. Decision-time rechecks remain required;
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

## Historical 2026-10-12 check (superseded where noted above)

Re-read S1-S8 (all inspected statements still present) and read the remaining
documentation pages: builtin types, functions, control flow, match, enums,
classes, interfaces, generics, errors, testing, standard library, C FFI,
intrinsics, formatter, roadmap, architecture, SIMD, TLS and protobuf. No
execution. No earlier classification was contradicted; notes were extended.
The record then remained a **partial review**: there was no specification or
versioned release (the package is `sun_0.dev`, the repository has no releases),
and F17, F24 and F27 are undocumented.

- Newly documented facts used in the record: exceptions were removed in favour
  of builtin `_Result<T, E>` and prefix `try`; integer `+ - *` wrap while `/`
  and `%` trap without running cleanup; fixed `array<T, N>` indices are not
  bounds-checked at run time; integer matches without a wildcard fall through
  silently; interfaces dispatch through borrowed views and cannot be downcast;
  atomics offer only acquire/release orderings; the docs state there are no
  macros; WebAssembly, lldb stepping, DDS and generic value parameters are
  roadmap items.
- Documentation conflicts to resolve against a pinned compiler before use as a
  contract: classes "are value types ... passed by value (copied)" versus
  compound values moving on assignment; explicit lifetimes "Never needed"
  versus named lifetimes; interface extension documented on the interfaces page
  but "Interface inheritance" still planned on the roadmap; "A thread never
  outlives the scope that spawned it" versus movable capture-free handles; the
  testing page calls unsynchronized writes to a shared module variable a data
  race, so race freedom is not a general guarantee.
- Not read: the Examples page and the Semantic Analysis / Code Generation
  architecture subpages.
