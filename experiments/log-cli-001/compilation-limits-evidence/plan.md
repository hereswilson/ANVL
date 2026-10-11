# Explicit semantic compilation limits: September 30

Owner approved the existing SemanticLimits type through one source pipeline and
its source-owned reference adapter; old wrappers/defaults remain unchanged.
No stable capacity, ANVL ABI, runtime charge or admission policy changes.

TDD: forwarding stubs first ignore the new parameter to expose behavioral red
failures, not missing-symbol errors. Tests require finite narrow limits to fail
before admission/execution, exact structural boundaries to pass and one-below
to reject, default whole-kernel rejection to remain, explicit old limits to
preserve source identity/output/failure phases. Independently expected return is
42, not differential agreement alone. Structural boundary counts are measured,
not independently proven. The whole unchanged kernel must compile under the
explicit diagnostic profile before claiming the blocker cleared.

Preregistered first diagnostic profile: semantic nodes 1024 and provenance
records 2048; every other semantic limit unchanged. Finite diagnostic capacity,
not production defaults. If another stage fails, retain the result and identify
the actual limiting resource rather than automatically raising all limits.
Reference execution still compiles original source and owns its context through
input/output admission; no fabricated or externally supplied compilation.

Build separately; execute release test binaries through the existing native
runner with 60000ms and 1048576-byte output caps. Retain red/green stdout/stderr,
source fingerprints and two-host focused results. After both prerequisite lanes
close, rerun the affected gate once and report the next genuine failure.

Initial test build exposed an unsupported PartialEq comparison of typed output
wrappers; corrected to compare their actual semantic observations. Setup failure,
not behavioral red evidence.

First green attempt cleared the whole kernel (663 stored nodes and provenance
records per width) but exposed an incorrect test assumption: stored node count
is not the only use of max_nodes. The existing per-definition dependency walk
charges the function type, return type and expression type. The two-node literal
program therefore needs max_nodes=3 and provenance=2. Correct the test to that
source-traced exact boundary; do not change compiler accounting. Failed attempt
is retained as green-windows and boundary-diagnosis-windows, not relabeled.

Primary-source research checked at owner request before approval:
[Rust compilation limits](https://doc.rust-lang.org/reference/attributes/limits.html)
and [Clang implementation limits](https://clang.llvm.org/docs/UsersManual.html#controlling-implementation-limits)
support explicit compile-time resource controls as established practice. Their
units/defaults do not justify ANVL's numbers. This change reuses ANVL's existing
finite limits and leaves defaults alone; current workload evidence determines
diagnostic sufficiency, not a production recommendation. Prior SLSA/artifact
verification research supports binding the separate M1F successor evidence to
actual inputs, not retrospectively changing old measurements or certification.

Read-only plumbing review found no concrete defect: defaults, same-limit
materialization/interface, source/context ownership and distinct failure phases
are preserved. This is agent inspection, not external review or executed proof.

## Approved stage-configuration successor

September 30 owner approved proceeding after clarifying that final production
limit tuning can wait but existing safeguards remain. Add one CompilationLimits
value containing the existing semantic/elaboration/SSA types, additive entrypoints
and unchanged old signatures/defaults. Frontend limits, runtime accounting and
input/output admission remain separate. No general limit framework or dependencies.

First forwarding stubs ignore the new elaboration/SSA fields: executable tests
must fail on too-small stage limits, not missing APIs. For real source, measure
graph/instruction counts, verify exact limits and one-below rejection before
admission/execution, and anchor successful output to literal 42. Also preserve
identity, context, old limits and compilation/input/output failure phases.
The previous whole-kernel test must still demonstrate the old semantic failure;
the semantic-only API must retain its separate 1024 executable-node rejection.

First full-source diagnostic configuration: semantic 1024 nodes/2048 provenance,
elaboration 2048 nodes (other fields unchanged), SSA defaults unchanged. Record
actual structural sizes, not an assumed required size. No SSA cap failure is yet
observed; plumbing it is not a reason to raise it. Existing source-owned reference
execution remains the only route to its private output wrapper. Use unique
stage-* and decoder-v2-* labels through run.ps1, 60s/1MiB per binary. After this
coherent candidate, replay affected tests on both hosts and strict lint/format.
Production numerical tuning is deferred to LOG-005 with actual full workloads.

## Approved type-checker configuration successor

September30 owner "Okay do that", after the research/tradeoff explanation,
approves adding existing TypeLimits to CompilationLimits with defaults and
accounting unchanged. This resolves the repeated frontend-configuration blocker,
not the remaining LOG005 goal or production numerical qualification. Reuse the
same compiler and source-owned adapter; no new constructor, source syntax,
unbounded setting, dependency, diagnostic code or host grant.

Add the public field/default first but leave the checker wired to its old
constant for the behavioral red. A literal42 source must still execute at its
measured operation/response boundary, while one-below budgets must reject with
T3007 before semantic admission or input handling in every route. Direct checker
metrics locate forwarding boundaries, not an independent proof of accounting.
Retain identity, invalid-source rejection, explicit default equality and old
entrypoint rejection of the whole record kernel. Capture this fail-first run,
then forward the field at the one shared check_modules call.

Replay on both hosts and widths, preserving existing60s/1MiB runner bounds.
Keep historical semantic/elaboration boundary coverage against the frozen JSON
kernel; a larger current source's earlier frontend failure must not erase those
witnesses. Then use the previously measured finite response131072 diagnostic
allowance for the unchanged full record kernel and retain any next-stage failure
before changing only the relevant harness allowance. No auto-growth or production
default changes. Whole record execution, four faulty-result controls and actual
memory/work measurements remain separate obligations.

## October 4 terminal-render allocation discriminator

Consumer: LOG-004 complete-controller resource cost before LOG-005 live
qualification. Reuse the approved two-record literal transcript, exact output,
exit, compiler/runtime allowances, CountedSystem allocator and existing runner.
No compiler/runtime production source, defaults, accounting or grants change.
This is validation-first experiment work, not a new implementation TDD claim.

Compare the unchanged assembled source against a diagnostic variant with exactly
one additional `render_next` call after the successful report loop and before
stdout flush. The extra call must return status 0 and used 0; otherwise the
variant panics. Both cases retain independent literal stdout/stderr/host-event
expectations and run W32/W64 on reference and SSA. One isolated warm-up and one
reported sample per route, serial Windows then Ubuntu; no throughput/speedup or
statistical claim. Compile and compile/admit/replay/structural-validation are
reported separately; neither is live I/O or total process memory.

Hypothesis: whole-table argument materialization contributes to the reference
cost. Counterevidence: SSA array updates also copy, and compilation, transcript
cloning, type admission and output validation contribute to both measured totals.
A reference-only allocation increase supports a call-boundary contributor, not
the entire baseline or peak. Similar increases or a failed probe require source
attribution before further optimization; do not simply increase allowances.
Stop after the paired observation and reviewer interpretation; reopen only for a
specific unresolved cost or correctness discriminator. A deliberately wrong
terminal-byte expectation must fail against unchanged literal acceptance.

Root owns builds, measurements and records. `allocation_probe_review` is a bounded
read-only GPT-6.1 Sol/high challenger; no competing measurement or source edits.
Archive each executed source variant and binary before rebuilding. Preserve the
previous controller receipts as dated evidence, not newly rerun results.

October 4 result: [eight bound runs](../decoder-evidence/controller-allocation.json)
close this discriminator. Both hosts reproduce request/peak counts at both
widths. W64 extra whole-reference requests are 106,442,410 bytes versus 1,771,262
for SSA, including 1,321,724 extra compile bytes. Subtracting the compile change
is approximate attribution only. Both whole peaks rise just 34,565 bytes;
do not subtract independently measured peaks. Timings are inconclusive. A wrong
`extra.used != 1_usize` guard fails the unchanged acceptance on both hosts at the
first W32/reference warm-up (missing flush, ExtraHostResponse). Restored original
harness passes all four routes per host. No production source changed.
The immutable `../decoder-evidence/controller-archive/terminal-probe-1/compilation-plan.snapshot`
retains the preregistration bytes bound by those runs; this paragraph is closeout,
not a retroactive executed input.

### Next bounded implementation: reference call snapshots

Consumer: the measured LOG-004 reference argument-copy cost before LOG-005 live
qualification. Root owns the one implementation/build queue. The read-only
GPT-6.1 Sol/high challenger recommends private `Environment` owned/shared storage
and call-argument staging; broad `Signal::Value` replacement is unnecessary.
This is a candidate, not executed optimization evidence or a public rule change.

Use existing `std::rc::Rc` and copy-on-write, as already used in private SSA
storage. Only direct local reads used as read-mode arguments, initially non-affine
arrays/tuples/records, are eligible. Keep ordinary, complex, take/inout and affine
paths on existing behavior. Validate target/shape and charge the whole value at
the same point. Preserve current continuation checks, control-node transitions,
saved bindings and reverse restoration; snapshot handles must not become live
binder aliases. Mutable access invalidates metadata before copy-on-write. No
public RuntimeValue/schema, dependency, defaults or accounting change.

Before implementation, freeze independently expected behavior and exact reference
counter/limit boundaries. Required discriminator: capture an array as argument
one, mutate the caller's first element from 1 to 7 while evaluating argument two,
then return literal 17 (captured 1, caller 7), not 77. Cover indexed mutation and
whole-binding replacement; raw-graph cases retain validation timing when source
alias rules would prevent construction. Preserve affine drops, panic/abrupt inout
copyback, recursive/shadowed bindings, contracts and exact/one-below limits.
Add a failing resource-cost witness if the functional semantics already pass;
do not call an API/setup failure a behavioral TDD red.

Run affected environment/runtime/inout/index-read checks and fault controls once
the candidate stabilizes. Then rerun the unchanged baseline/extra terminal pair
on serial Windows/Ubuntu and compare requested allocation against this archived
baseline. Keep it only if it preserves behavior/accounting and materially removes
the identified copying without an unacceptable full-workload tradeoff. If sharing
requires altered rules, stop for approval; if it fails the discriminator or grows
into a broad interpreter rewrite, retain failure evidence and reassess the smaller
candidate rather than repeatedly rerunning unchanged measurements. Stable limits,
OS-memory qualification and live CLI success remain separate later gates.

October 4 closeout: [reference-snapshots.json](../decoder-evidence/reference-snapshots.json)
retains the real allocation red, implementation, independent preservation checks,
two fault controls per host and byte-identical restored production. Seventy
distinct regular tests pass per host, including four risk-selected controller
cases; not a new pass of all sixteen controller cases. Forty-nine bounded receipts
and exact archived source/binary variants reconcile. The full two-record reference
requests fall from 4.226 GB to 2.208 GB, while peak requested heap falls only
6.37 MB to 434.3 MB. Extra terminal-call requests fall from 106.44 MB to 2.76 MB,
including unchanged added compilation requests of 1.32 MB. Both hosts agree;
SSA counts are unchanged. Timing and physical-memory qualification remain open.
The ignored diagnostic's final release-guard lint correction is archived and
replayed; no production or oracle change followed the restored controls.
Retain the private optimization. The next delivery batch is admitted bounded live
dispatch in the main plan; do not repeat this experiment without a specific
regression, changed input or unresolved cost question.
