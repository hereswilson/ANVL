# M2-003: bounded validation and wrong-code detection

Authority: accepted Decision 0040 and its unchanged proposal. M2-003 complete.
This strengthens the first one-function, no-import u8/bool backend. It does not
complete Component/WIT, host effects, inout, or restricted-host enforcement;
those remain explicit M2-004/M2-005 requirements, not vacuous passing cases.

## Test plan and boundaries

Start with boundary tests for control frames (64 including the function), operand
stack (4096), and local declaration groups (4096, including zero-length groups).
The three over-limit cases failed before implementation. Keep 1 MiB module bytes,
4096 locals and 100,000 operators; reject before excessive state grows. These
are compiler-private acceptance limits inside the approved profile, not new
language semantics, public schemas, or expanded feature/capability authority.

Use the already pinned wasmparser 0.258.0 incremental type validator and WASM1
mask. Inspect sections before feeding them to it; inspect each instruction and
bound its control/operand state while type-checking. No hand-written substitute
for Wasm's polymorphic unreachable-stack rules. All imports are forbidden in
this empty-capability slice, even an empty non-emitted import section. Future
capabilities require actual closure/enforcement decisions, not relaxed defaults.

Final upstream-source review found a pre-validation allocation route: the
general parser can reserve recursive-group storage from a declared count before
WASM1 rejects GC. A second red/green regression now requires the Core-1 function
type tag before decoding its payload, including a forged million-type group.
Supported parameter/result types remain checked by the upstream type validator.

The fixed tests include exact boundaries, malformed types/indices/control,
truncation, duplicate/unknown/forbidden sections, and a deterministic campaign
of bit flips, deletions and generated random bytes. Accepted byte mutants are
independently validated by V8 but NEVER instantiated or assumed equivalent.

The semantic campaign compiles 296 checked-source programs (eight edge cases,
256 seeded trees and 32 reduction candidates), including nested branches, lets,
checked operations, both boolean values and first-panic ordering. A test-only
bridge projects the actual checked graph to the existing independent Python
model's input. It shares input and identity mapping, NOT evaluation rules or
result computation. Every postorder input node maps to its checked structural
subject; full panic definition/node/payload are compared, not just a message.
Primary and SSA observations must agree before external engine tests.

Four wrong-code families alter actual valid bytes: literal, overflow guard,
branch choice and panic site. All 32 variants must pass binary validation yet
fail the V8 semantic comparison. Exhaustive removal of three pure, unused let
statements gives eight candidates per family; actual execution disagreement is
the interestingness predicate. Forward/reverse candidate order must retain the
same smallest case. This is exact minimization over those removable statements,
not a general C-Reduce-style reducer or a claim of global program minimality.
The four no-wrapper sources and byte mutations are permanent regressions in
`crates/anvl-wasm/tests/campaign.rs`; any newly discovered real mismatch must be
added separately and block progress/publication until resolved.

## Research and alternatives (2026-09-03)

The earlier 38-source architecture study remains the baseline. This follow-up
focuses on validation, testing and the boundary between validity and correctness.

- [Wasm instruction validation](https://webassembly.github.io/spec/core/valid/instructions.html)
  specifies typed control and unreachable-stack behavior. The live document is
  Core 3.0; only Core-1.0 instructions accepted by the pinned WASM1 validator are
  enabled here. Local pinned upstream `validator/func.rs` and `operators.rs`
  were inspected for `payload`, `read_locals`, `op`, stack heights and expression
  completion. Online docs returned older releases/unavailable exact-version
  pages, so they were not substituted for the actual 0.258.0 source/API.
- [Wasmtime security and correctness](https://bytecodealliance.org/articles/security-and-correctness-in-wasmtime)
  combines malformed-input fuzzing with valid generators and differential
  oracles. We use both strata. This bounded deterministic campaign is not
  continuous coverage-guided fuzzing, and its case count is not coverage proof.
- [Csmith (PLDI 2011)](https://users.cs.utah.edu/~regehr/papers/pldi11-preprint.pdf)
  motivates well-defined generated programs and diverse feature combinations.
  We apply that mechanism to ANVL's checked slice; C's undefined behavior and
  Csmith itself are not ANVL semantics or tools we can directly reuse.
- [Cranelift's 2021 report](https://bytecodealliance.org/articles/cranelift-progress-2021)
  documents diverse executable oracles and semantics-preserving mutation.
  Our valid wrong-code controls deliberately do NOT preserve semantics: they
  test the detector. Existing M2-002 alpha-rename/formatting replays cover a
  separate semantics-preserving stratum.
- [Relational compilation](https://people.csail.mit.edu/cpitcla/thesis/thesis.html)
  explains witnesses and checking individual translations. The bridge and
  oracle comparison test individual translations, but are not a mechanized
  proof of all programs, nor a new trusted certificate format.
- [April 2026 runtime advisories](https://bytecodealliance.org/articles/wasmtime-security-advisories)
  reinforce keeping exact runtime pins and limits; testing does not establish
  absence of vulnerabilities. We retain the existing 48.0.1 binaries and hash
  checks rather than implicitly upgrading to a current default.

Compared approaches: (1) existing whole-module validation alone is the simplest
baseline but the red tests show missing structural limits; (2) a custom typed
stack simulator duplicates difficult rules; (3) interleaving allowlist/budget
checks with the existing incremental validator closes the measured gaps with
no new dependency (selected). For fuzzing, uniform bytes mostly hit parser
rejection; structured checked-source generation reaches semantics (both used).
General wasm-smith/mutate and coverage-guided engines remain useful expansion
options, but most general modules exceed this deliberately tiny subset.

The cross-layer combination (actual graph identities, independent semantics,
valid wrong-code detectors, and deterministic reduction) raises the testing bar
without a second compiler, solver, or speculative certificate architecture.
It is an engineering synthesis, not a novelty or superiority claim. Revisit
coverage-guided generation/reduction when new operations or coverage evidence
show gaps; revisit bounds when representative valid workloads exceed them.
Ponytail influenced reuse of the parser and Python model rather than new engines.

## Reproduction and completion

```powershell
pwsh -NoProfile -File experiments/wasm-validation-001/check.ps1
pwsh -NoProfile -File experiments/wasm-validation-001/check.ps1 -LinuxRuntime
```

Both modes require the existing hash-pinned Wasmtime and exact Node/V8 versions;
missing tools fail, not skip. Python uses the unchanged independent model. Node
has a 30-second process deadline; each Wasmtime run has fuel 1,000,000, runtime
deadline one second, and outer process deadline 15 seconds. These are test-harness
bounds, NOT the promised M2-005 production execution contract. Linux mode runs
native Wasmtime through WSL; compiler, V8 and Python remain Windows processes.
It is neither another ISA nor another physical host.

Resource trial ceilings, set before measuring: five fresh Windows debug test
processes per suite; validation <=5 seconds and <=128 MiB peak working set;
296-case compile/emission/primary/SSA corpus <=30 seconds and <=256 MiB. Startup
is included; cargo and external engines are excluded. The process API returned
no memory value after exit, so the OS high-water mark is sampled every 10 ms
while alive; final growth may be missed and this is not an enforced memory cap.
Missing measurements fail, never become a zero-memory result. This detects gross local
regressions, not representative runtime or compiler performance superiority.

Windows and native Ubuntu Wasmtime replays, resource measurements, affected
M2-002 replay, and the final aggregate repository gate passed. CI runs the Rust
tests and `check.ps1 -RecordedEvidenceOnly`: it checks the entire prior emitter
input closure plus every current Wasm source/test and the independent-model and
campaign scripts. Three negative controls cover stale/missing/incomplete evidence.
CI does not claim a fresh external-engine run. Hash drift requires both focused
modes to run again before refreshing records. No owner approval, historical
scored record, authority hash, or RELEASE-001 was rewritten.

M2-004 is next. Its separately versioned Component profile and real host/inout
coverage cannot be claimed under the current no-import/no-memory metadata schema.
The parent goal continues through M2-005, including necessary prerequisites and
owner decisions. This milestone is not a substitute for either later slice.
