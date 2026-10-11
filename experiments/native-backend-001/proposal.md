# M3 native architecture recommendation

Status: proposed; repository-owner approval required. M3-GATE is in_progress.
Date: 2026-09-05. This is an architecture-selection result, not a production
native compiler, stable ABI, new supported platform or public-release claim.

## Proposed Decision 0044

Use **N02: direct, conservative LLVM lowering from verified Core SSA** for the
first bounded production native backend. Keep the input boundary backend-neutral,
retain N01 (MLIR/LLVM) for future measured high-level/domain needs, and retain
N03 (restricted C/GCC) as an experiment/differential control. Keep the existing
M2 Wasm delivery path independently available. Do not require the P07 closed
evidence-carrying checker in production.

This explicitly proposes changing the guide's mandatory initial MLIR-to-LLVM
route, not removing MLIR from the portfolio. Until approval, the guide baseline
is unchanged. Approval would authorize the direction and first contract/TDD
slice, not silently approve every future public schema, ABI field or limit.

## What supports it, and what does not

[Reconciled research](closeout/research.md) maps all twelve research strata and
all P01-P08 obligations. [Comparison inputs](closeout/comparison.json) state
every candidate's ten hard requirements, eight ratings, evidence and uncertainty.
[Computed results](closeout/comparison-results.json) retain the original weights.
[Closeout checklist](closeout/plan.md) tracks the approval boundary.

Three routes preserve the frozen scalar, calls/inout, host-event and aggregate
observations on x86-64 Linux. Their agreement is useful, but N01/N02 share LLVM;
all routes share parts of the projection, admission, runner and observation
transport. Full semantics, UB freedom, target support and independent review
are not proved by finite success. P04 supplements this with UB-aware executed
LLVM paths; P05/P08 separately qualify object identity and bounded provenance.

N02 avoids an extra conversion layer for already lowered SSA while retaining
LLVM target/optimization/debug infrastructure. MLIR's reusable dialects become
valuable when a concrete domain operation or transformation benefits from them;
this experiment found no such requirement for the initial seam. This is a
reversibility/scope judgment, not proof that direct LLVM is universally better.

| Alternative | Strongest reason to choose it | Reason not selected as the first default now |
| --- | --- | --- |
| N01 MLIR/LLVM | Existing guide direction, structured legalization, future domain transformations | Additional conversion/provenance seams; no measured domain-specific benefit for this already lowered subset. It is the strongest architectural fallback. |
| N03 C/GCC | Lowest measured compiler-pipeline medians here, readable output, diverse code generator | Another language's sequencing/UB/alias rules and source-debug mapping; only one native target closure exercised. Strongest measured compile-cost alternative, not rejected as intrinsically slow. |
| N04 Cranelift | Rust library, compilation-latency and verification/defined-IR design | ANVL standalone semantics, ABI, debug and replay still unqualified. Existing Wasmtime use does not qualify a direct SSA adapter. |
| N05 Wasm AOT | Reuse accepted portable lowering and runtime | Serialized native cache requires separate trusted-byte/configuration admission; not a replacement for the planned native artifact/ABI portfolio. M2 remains useful. |
| N06 verified infrastructure | Mechanized compiler correctness within explicit boundaries | ANVL translation/runtime correspondence is unproved. Public CompCert commercial restrictions apply to that distribution, not CakeML or all verified approaches. |
| N07 direct emitter | Small dependency footprint and complete control | No qualified ANVL encoding/relocation/ABI/debug implementation; substantial maintenance obligations become ours. |
| N08 extra checked lowering | Seeded rare-input bug detected beyond five ordinary boundary cases | One exact template also rejects equivalent spelling; extra cost/trusted base and insufficient wider coverage do not justify a mandatory mechanism. |

No complete central score or runtime winner is asserted. The runtime/memory/size
axis remains unknown. The explicitly partial, 92%-weight view scores N02 62.17,
N03 56.30 and N01 56.09 out of 100. N02 remains first when each further axis is
removed, but plausible intervals overlap and all three can win. Scores organize
judgment; they do not prove optimality. The owner can reasonably prefer N01 or
request a targeted Cranelift/latency experiment before changing the baseline.

P06 retains all measurements/outliers. In particular, N02's guarded-divide O0
compile median is worse than N01's. Common driver/containment costs dominate
runtime interpretation, and process RSS is not isolated guest memory. No
application, cold toolchain build, in-process API, energy or physical-hardware
performance conclusion is supported.

## Contracts the implementation must preserve

### Semantic and backend boundary

Only `anvl-ssa::VerifiedProgram` or a separately validated, exactly bound export
may enter lowering. Keep ANVL source semantics, semantic identities and public
interfaces authoritative. A backend result includes target/profile identity,
output/provenance bindings and explicit diagnostic/unsupported outcomes; LLVM
IR is a private versioned artifact, not public semantic interchange. Reject
unsupported operations rather than inventing values or falling back silently.

Begin with textual LLVM behind a small exact-version tool adapter. This reuses
the measured pipeline and isolates compiler failure without introducing a
large foreign-library binding. It is a first implementation choice, not an
API-performance result: compare an in-process LLVM API or Cranelift before
optimizing tool-launch latency. Never execute flags/commands supplied by an
untrusted report; construct a closed argument list from admitted configuration.

### LLVM assumptions and optimization

Use explicit checked branches/panic representation and conservative integer,
pointer, alignment and effect operations. Do not speculate failing operations,
invent `nsw`, `nuw`, `exact`, `inbounds`, `nonnull`, `noundef`, `noalias`, lifetime,
range or fast-math promises without independently established premises.
Floating point, concurrency, general allocation/FFI and richer source types
are not added by this decision. LLVM verification is structural, not semantic.
Optimizer/version/pass changes require fresh affected differential, UB and
directed-mutation evidence; unsupported validation never becomes a pass.

### Targets, SDKs, cache and reproducibility

Separate build host, tool-execution host and emitted target. A target descriptor
must bind triple, endianness, pointer/source widths, data layout, CPU/features,
object format, calling/unwind conventions, relocation/code model, profile and
compiler-versioned internal ABI. Derive/check layout through the selected
backend; do not infer it from `usize` alone or copy the x86-64 probe layout to ARM.

Resolve only configured, vendored or locally pinned SDK closure: compiler,
assembler/linker/object tools, sysroot, headers, runtime libraries, compatible
versions, hashes, licenses and provenance. Missing/changed SDK, unsupported
target, incompatible ABI and unavailable validation have distinct fail-closed
diagnostics. No ambient PATH discovery, SDK download, system-library substitute,
or remote execution is implied by compilation.

Cache identity must bind verified SSA/semantic version, target/ABI/profile,
exact tools and dynamic closure, SDK, runtime, optimization/debug options and
compiler identity. Separate reusable semantic identity from host-bearing debug
provenance. Verify cached bytes and metadata on admission. Never deserialize
untrusted native caches as if they were validated portable Wasm. Determinism
tests control filenames/paths/timestamps/seeds explicitly and retain failures;
P05's same-path repeats do not establish relocation across build roots.

### ABI and runtime

The experiment's initialized tagged buffers are an observation/test ABI, not
a frozen production calling convention. M3-001/003 must specify and compare
exact entry/call signatures, aggregate layout, panic owner/site/payload, ordered
normal/panic inout copyback, alias obligations, stack/resource handling and
link compatibility. Keep internal ABI compiler-versioned. Public C/system FFI,
variadics, exceptions/unwind and ABI stability require later explicit evidence
and approval; a correct object header does not qualify them.

Native instructions have no inherent Wasm sandbox. A capability declaration
does not enforce native execution authority. Guest code must not be loaded into
the compiler process. A declared contained execution profile needs actual OS
filesystem/network/process/syscall and memory/time/output enforcement, external
effect recording and failure/reap tests. Missing enforcement fails closed.
The existing runner proves only its frozen restricted local contract, not a
production hostile-code service. Runtime services remain explicit/pay-for-use;
no mandatory GC, Wasm VM or general host API is introduced.

### Debug, agents and assurance

Keep source/node/SSA provenance separate from object bytes. Native PC/line,
backtrace, variable/location and panic mapping need actual source-level tests,
including optimized loss and stale mappings. SSA projection line 1 is not a
finished debugger. Agent/tool consumers use the same deterministic diagnostics,
profiles and validation as humans; no model/provider owns semantics or approval.
No AI usability/productivity improvement follows solely from machine-readable
receipts.

Use source, SSA and independent semantics as ordinary oracles, with complete
values/PanicInfo/effect prefixes/inout outcomes, valid-but-wrong controls and
target-specific probes. Add translation validation where a pinned tool supports
the actual transformation; record unsupported rules/timeouts separately. P07
may remain a test instrument but cannot serve as arbitrary LLVM equivalence or
replace source-to-native differential checking. RELEASE-001 independent review
and all external certification/market claims retain their own gates.

## Ordered implementation slices after approval

These are proposed backlog slices, not newly completed task records or a
replacement for the guide's M3 exit requirements. Each task must freeze its
exact profile/inputs/limits before implementation, run real TDD for behavior,
refresh material research, retain failures, and update the same evidence ledger.

| Slice | Depends on | Deliverable and exit condition |
| --- | --- | --- |
| M3-001 Native contract/admission | accepted 0044 | Bounded target/SDK/internal-ABI and result contracts, compatibility/unsupported diagnostics and closed tool adapter. Test missing/stale/escaped SDKs, bool/integer ambiguity, identity and authority controls before any lowering. Public schema/ABI decisions still require explicit approval. |
| M3-002 Scalar native vertical | M3-001 | Production verified-SSA-to-conservative-LLVM for the approved scalar subset; compile/link/run on declared x86-64 Linux profile. Complete source/SSA/independent/native equality, guarded failures, O0/O2 and valid-but-wrong controls pass. |
| M3-003 Calls, inout and aggregates | M3-002 | Versioned private call/panic/copyback/layout contract and production lowering; actual offset/stride/alignment queries and value-preserving faults qualify it. Reject unsupported alias/FFI/unwind shapes. |
| M3-004 Restricted native host/runtime | M3-003 | Explicit capability/runtime profile, independently recorded effects, partial I/O and panic prefixes; hostile-input/process containment, resource ceilings and fail/reap controls. No general networking/FFI/concurrency implied. |
| M3-005 Source debug and reproducibility | M3-003; M3-004 for host traces | Actual source PC/line/backtrace/variable and PanicInfo maps, deterministic diagnostics/cache admission and same/different-root rebuild tests; provenance-loss/stale-debug controls. Not just SSA line-1 markers. |
| M3-006 SDK/cross-target qualification | M3-004, M3-005 | x86-64/AArch64 Windows/macOS/Linux per-target SDK/license closure, object/link/execution and target-specific ABI/debug evidence. Account for missing SDK/host cells explicitly; acquire authority for external hosts/services as needed. Object-only or emulated evidence cannot silently earn native tiers. |
| M3-007 Optimization/assurance closure | M3-002 through M3-006 | Supported translation-validation checks, generated semantic-path/metamorphic fuzzing with reductions, directed UB/fault controls, representative compile/runtime/memory budgets and full M3 audit. Revisit alternatives where evidence changes. All guide target/tier gates accounted for before declaring M3 complete; RELEASE-001 unchanged. |

M3-005 preparation can overlap host work; target/SDK inventory can be read early.
Final cross-target and assurance closure wait for the exact implemented profile.
No new paid service, hosted campaign, public repository or native platform
support claim is authorized by this sequence alone.

## Revisit and rollback

Reopen the choice before an expensive commitment when: a concrete domain needs
MLIR transformations; native compilation latency becomes an observed user
bottleneck; Cranelift supplies qualified equal semantics with a useful cost
region; a proof bridge/checker earns useful wider detection; new ABI/debug or
target needs defeat the adapter; a security advisory or mismatch invalidates
the current toolchain; or representative workloads change the tradeoff.

Retain the source/SSA interpreters, M2 Wasm backend, frozen native corpus and
mismatch regressions. Disable/remove the N02 adapter without changing source
meaning or public interface identities; invalidate incompatible native caches
and rebuild from verified input. Do not reinterpret old ABI versions or silently
switch a requested artifact/containment profile. The final owner-approved
proposal digest is the adoption boundary, not a green test or an agent's score.
