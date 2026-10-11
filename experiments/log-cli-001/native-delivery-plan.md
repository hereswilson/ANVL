# Native execution for useful log delivery

Owner approval: October6 2026, "Ok let's make it a goal and make sure we're doing
it correctly". This retains the approved LOG005 execution detail, not a claim
that its goal is currently active or a replacement for its original acceptance
or the complete M3 exit contract. The October9 repository-assessment goal in
[Current execution](plan.md#current-execution) now owns the queue. Missing native
app/host features below are a retained implementation backlog, not work to start
under that cleanup goal. The part26/27/30 checkpoints retain their dated scopes;
use the owning plan for later qualification and current blockers.

## Starting evidence and authority

Reuse Decision0044, the native scalar/call/layout/host probes, part13's successful
real-source-to-SSA inventory, parts11/19/20's retained improvements, part12's
independent oracle, and part21's archived failed packing candidate. Older
timings/profiles keep their source/configuration limits. Repeating an unchanged
experiment needs a material new hypothesis.

Internal native admission, scalar/control-flow lowering, aggregate/call/copyback
and restricted host integration required by the real application are approved.
Implementation follows M3-001 through the applicable M3-004 obligations. Relevant
debug, provenance, artifact admission and reproducibility accompany each slice.
Routine private implementation choices proceed under that scope. Changes to
semantics/accounting, public schemas/ABI, grants, stable profiles, installations
or expanded authority require a concrete owner proposal. No commit/push/release
is included. Full platform parity/self-hosting and the other proof apps remain
later milestones.

## Execution queue

1. Native input/target admission: owned verified SSA must be re-admitted against
   its checked source context and caller-owned admission budget. The first
   target is x86-64 Linux with W64 source pointer width. Reject missing context,
   incompatible width and unsupported types/operations explicitly. Reuse the
   existing exact tool/closure pins for executable checks; SDK admission is not
   an execution permit.
2. Scalar vertical: constants, typed comparisons, real branch/edge transport,
   checked arithmetic and cyclic control flow. Build from real ANVL source,
   compare reference/SSA/independent/native results and panic subjects, and
   retain wrong-result/branch/guard controls. Test both O0 and O2. Admit only the
   implemented subset. Use the existing contained native experiment controller
   as the initial execution harness; record that it is not a production launcher.
3. Aggregate/call vertical: compact layouts, fields/indices, large fixed arrays,
   aggregate calls and alias-safe normal/panic inout copyback. Include real
   grouping operations, snapshot behavior and boundary conversion costs. Freeze
   private layout/call contracts before implementation; do not promote the old
   scalar observation transport as a general ABI.
4. Real kernel and CLI: execute the actual ANVL application through the native
   path with required host effects and containment. Retain exact output/error
   behavior and independently collected effect observations. Qualify artifact
   reuse, deadlines, memory/output bounds, partial I/O, flush and reaping.
5. Original LOG005 closure: supported routes and exclusions, Windows/Ubuntu
   commands, capacity/streaming behavior, applicable current A1/P03, clean setup,
   full repository checks and reproducible results. Close dependencies only
   from current evidence. Unsupported native Windows remains explicit until its
   own target/SDK/ABI/runtime evidence exists.

Each step yields executable behavior and a bounded evidence record. Failed
prerequisites are reduced and resolved in dependency order. A prototype or
benchmark does not complete LOG005. No stage can claim complete M3 qualification.

Part26 qualifies existing-source unsigned checked arithmetic, comparisons and
cyclic projections with exact artifact-owned PanicInfo at O0/O2. See
[scoped results](native-arithmetic-part26-results.json). Static panic/assert,
aggregates/calls/copyback and hosts remain in the same queue; prototype table
decoding is not production artifact execution admission or logical accounting.

Part27 implements the compact checked-source memory shapes needed by the real
Group[4096]/order/byte buffers. Independent LLVM target probes qualify sizes,
alignment, offsets and strides—not ANVL aggregate execution or physical peak.
[Results](native-layout-part27-results.json) retain source/identity/fuel/fault
evidence. Next wire actual aggregate fields/bounds, then grouping calls/mutation
and snapshot-correct normal/panic copyback; typed transport and runtime gates
remain prerequisites. No later milestone or public contract is adopted.

## Measurement and experiment contract

Part30 [qualifies the minimum private copy/read slice](native-memory-runtime-part30-results.json):
26 primitive rows/five faults, then seven frozen ANVL sources at O0/O2 with all
four original wrong artifacts caught. All18 source objects reused; failed part29
receipt unchanged. Guard-map and receipt-symlink review corrections are checked
separately. Explicit hidden static leaf adds no ambient library/public API/grant.
This clears the read prerequisite, not real-app performance/physical memory or
production admission/accounting. Proceed to needed private aggregate calls/update/
normal and panic copyback, then hosts and actual CLI. Reopen copy strategy only
when real native app measurements or a named new runtime requirement warrant it.

The following part29/28 paragraphs are dated failure evidence, not the live queue.

Part29's [memory-backed correction](native-memory-part29-results.json) passes full
Group[4096] codegen and the original six source fixtures at O0/O2. It is still
partial: swap O2 introduces memcpy and cannot statically link without an explicit
private runtime leaf. Qualify that leaf's byte extents/return/register/zero/unaligned
and fault controls; reuse the already-bound source objects in a separate receipt,
not an overwritten success. Original snapshot control and all seven O0/O2 fixtures
must pass before promotion. Compiler-produced memory routines are a real runtime
prerequisite; inline input intrinsics alone did not prove a no-libcall pipeline.
No ambient library/install/public ABI or source/accounting authority is added.

Part28's internal typed-value read candidate is [not qualified](native-aggregate-part28-results.json):
full4096-group O0 codegen crashes after source/reference/SSA agreement. Its smaller
objects and ordinary checks do not earn native support. Reuse frozen sources,
layouts, literals and failures for compact memory-backed field/index execution;
preserve value snapshots and parallel edge transport. Do not shrink4096 groups,
raise ceilings or change SDK/backend to bypass this finding. Aggregate argument,
call/update/copyback/host and original closure remain in the same queue.

Before native candidate measurements, freeze the exact source/tool/binary
bindings, workloads, comparisons, ceilings, targets and promotion/stop conditions
for that stage. Reuse existing literal outputs and the Python oracle, stating its
batching, startup and containment differences. Workloads include two records,
128 records, geometric record/group growth toward4096 groups, long records,
hostile inputs and worst-case report rendering. Time compilation, startup, run
and end-to-end separately; measure allocation and physical peak independently
of logical resource counters. Millisecond execution is a hypothesis, not a
whole-command acceptance promise. Diagnostic counter overrides do not establish
supported capacity or authorize permanent profiles.

For changed code, use focused TDD with independent expectations and meaningful
fault controls. Establish semantic agreement before performance. Freeze numeric
promotion criteria before measuring each optimization; keep failures, variability
and counterevidence. Repeated trials must address a specific uncertainty. Reuse
the reference path and validated improvements. Prefer existing facilities and
minimal code. LLVM verification and model agreement are supplementary evidence.

Every batch names its delivery need/material risk, owner, changed decision,
reused evidence, strongest relevant alternatives, discriminating check and
stop/reopen conditions. A different backend is reopened only for a material unmet
requirement or contrary result. No broad matrix campaign is a prerequisite.

## Coordination and freshness

Current execution in plan.md remains the single queue. Existing task/evidence
records own status; this file explains scope and tests. At most one implementation
helper plus read-only review may work in parallel; builds/benchmarks are serial.
Use appropriate available models under the owner's prior authorization. Preserve
unrelated changes. Record source/tool/binary bindings and update generated views
once per meaningful batch. Full checks belong at qualification boundaries;
rerun unchanged checks only for unresolved concerns or changed inputs.
