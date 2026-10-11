# B10 assurance evidence and backend review

PROCESS-018, 2026-09-29. **Status: finite B10 review complete; development gates remain.**
This review preserves Decisions0037/0044 and the seven approved Lean obligations.
No new formal scope, tool install, production semantics or backend is authorized.

## Evidence and questions

[The seven-statement audit](assurance-screening.md) already distinguishes valid
policy facts from operational compiler proofs. Existing mutation tests accept
any nonzero Lean exit, so infrastructure failure can masquerade as a semantic
kill. Stored correspondence labels do not themselves execute current Rust.
The separate Rust corpus replay is real, but does not repair omitted fields.

The [native reconciliation](../native-backend-001/closeout/research.md) and
[Decision0044](../../spec/decisions/0044-reversible-direct-llvm-native-baseline.md)
support reversible direct LLVM, retained C/GCC control and MLIR on an actual
domain need. The dated P07 checker caught a rare-input fault missed by five
boundary inputs, but rejected equivalent spelling and did not validate all
machine-code transformations. No runtime-speed winner was established.
This is sufficient to retain the accepted architecture, not close M3 production.

Primary sources accessed2026-09-29, selected rolling documentation:
[Lean validation](https://lean-lang.org/doc/reference/latest/ValidatingProofs/)
separates theorem meaning, kernel acceptance, trusted definitions, external
rechecking and isolation of unreviewed builds. New upstream checker tools are
not part of our approved pin.
[LLVM UB](https://llvm.org/docs/UndefinedBehavior.html) distinguishes immediate
undefined behavior, poison and undef; successful optimized execution cannot
justify invalid speculation in the original program.
[Alive2](https://github.com/AliveToolkit/alive2) offers bounded translation
validation with supported-IR and loop-unrolling limits, not a universal ANVL
source-to-native proof.
[CompCert's guarantee](https://compcert.org/man/manual001.html) starts at its
specified C semantics and relies on explicit environment/tool assumptions;
an ANVL front end and foreign runtime remain separate obligations.
These sources constrain claims; they are not fresh ANVL qualification.

## Frozen classification comparison

Reuse exactly the eight mutations from the unchanged approved
[test module](../mechanized-assurance-001/test_mechanization.py), the unchanged
[model](../mechanized-assurance-001/lean/Anvl/MechanizedAssurance.lean) and installed
Lean4.33.1 commit819816b2e0a3bf405af45ae5c7af2491d8f5bee6. No Lake dependency
resolution: direct installed lean.exe reads our generated source from stdin.

Compare A:any-nonzero exit, B:diagnostic classification, C:classification plus
exact source/candidate binding. Bind each mutation to the original model and
one declared first-occurrence substitution; retain the unchanged theorem text.
B accepts only exit1, nonempty structured error diagnostics, each in the
corresponding unchanged theorem's line interval, and recognized proof-failure
categories; unexpected non-JSON, warnings, import/parser errors, extra errors,
wrong theorem or timeout fail closed. C also requires exact expected source
bytes. Neither is a general Lean-proof or malicious-tool validator.

Controls: unchanged valid model; bad import; invalid syntax; a proof failure in
the wrong theorem; valid proof-error output attributed to altered source; mixed
proof and infrastructure errors; zero exit with errors; nonzero empty output.
TDD the classifier against literal synthetic diagnostics before running Lean.
Then run baseline, eight frozen mutants, bad-import and syntax controls.
Do not infer success merely from exit; retain complete diagnostics and exact
candidate hashes. The frozen module's opaque equality labels are not an oracle.

Bounds: 11 Lean invocations, one installed tool version check, <=60s each,
Lean -M512 internal memory limit; <=131072 output bytes each (postcapture check).
No claim of measured peak RSS; subprocess startup failure/timeout is not a kill.
Fresh operational correspondence and B1 source coverage are a subsequent bounded
slice of this review; do not mark B10 complete from these model faults alone.
No new proof statement or production implementation is needed to classify the
already approved mutations. Reuse stdlib; no new dependency or framework.

## Frozen current-observation slice

Before its implementation: reuse the current M1F Rust adapter directly for exactly
F03-inout-success, F04-inout-panic and X07-resource-abort-committed-entry-inout.
Each starts with4, its helper writes9, then returns9, panics with boom, or
requests a failing infallible box allocation respectively. Hand-read programs
therefore require committed i8(9) on all three complete outcomes.
Check full current source-Rust and SSA-Rust projections against literal expected
objects, not the corpus's stored expected objects or correspondence labels.
The X07 allocator response is injected; it is not an actual OS OOM test.
These inputs are executable-graph fixtures, not surface-source compilation.

Compare the weak Boolean projection (complete plus one committed output) against
the literal full-observation checker. Change committed9 to4 in each current
observation: the weak projection should still accept, while the exact checker
rejects. Also reject missing output, wrong case ID and a nonempty host event.
Malformed program schema must remain setup rejection, not a semantic kill.
TDD the acceptance predicate (false stub -> valid-case failures -> exact checks).
No theorem changes: T03's valid model fact cannot detect a value it does not model.

Reused adapter SHA25609561c55fb30cd530e926a97470e3608791ea8fe8854395a81290a3a1b0c1dd1;
corpus SHA2560b7bde533213f98578b074be7e6f7f2519a442d5774dcabfa61ffc29a444c810.
One offline Cargo dependency build, bounded standalone Rust harness using existing
artifacts; no new Cargo manifest/dependency. Compile180s/run60s, output131072bytes.
Preserve full raw observations and exact binary/library/source inputs.
T02 cleanup/contract execution and T06 machine-width operation correspondence
remain separate; this slice does not turn all seven labels into operational proofs.

Classification follow-through: the first run hit Windows console encoding after
two Lean invocations. JSON ASCII escaping fixes transport only. The second run
stopped after four invocations at a real proof error expressed as Application type
mismatch, initially not recognized. A new literal regression failed, then the
classifier accepted that known proof-error category. The completed eleven-run
campaign follows; all17 Lean invocations are accounted for, plus three version
checks. These repairs expose maintenance costs and are not erased or counted as
model semantic defects.

## Results, reconciliation and B10 disposition

**Finite B10 research/handoff complete.** Source:
[classifier](assurance-classification.py), [observation bridge](assurance-observations.rs);
[complete commands/results](backend-assurance-results.txt) preserve failures and repairs.
Four classifier tests pass after the recorded red/green cycle and one additional
diagnostic-format regression. Final Lean execution classifies all eight frozen
mutants as actual proof failures inside their unchanged theorem bodies. The
unmodified model compiles cleanly; bad import and syntax fail but are not kills.

| Evidence policy | Eight intended proof failures | Two actual setup failures counted as kills | Altered-source attribution |
| --- | --- | --- | --- |
| A: any nonzero exit | 8 accepted | 2 incorrectly accepted | No binding check |
| B: diagnostic category and theorem range | 8 accepted after one classifier repair | 0 | No binding check |
| C: B plus exact candidate binding | 8 accepted after one classifier repair | 0 | All eight changed-source controls rejected |

This is not a general semantic-error detector. The candidate substitution and
unchanged theorem bytes are reviewed; line ranges/categories alone do not prove
why arbitrary Lean code fails. JSON parsing, the driver, approved definitions and
the installed executable remain trusted. No malicious-tool isolation, external
kernel check or theorem-strength expansion was performed. Diagnostic wording is
a version-sensitive maintenance cost, as the retained false rejection demonstrates.

The actual Rust bridge then runs three graph programs through both current
interpreters. Six complete observations match independently enumerated expected
objects: helper writes9 through inout before return, panic or injected allocation
failure. Replacing the committed value by4 remains invisible to the weak Boolean
projection but fails the concrete checker in all six observations. Nine additional
missing-output/wrong-ID/extra-event fixtures reject. The false acceptance stub
fails the valid observation test; the completed harness passes three tests.
A deliberately weakened checker fails the wrong-value and wrong-ID tests, while
the malformed-input setup check remains green. These are useful finite oracles,
not a verified production checker or new proof about concrete stores.

Reused source-root261 remains
`f34f3cd2ed1fb4032253c0f70eff9c4515f222fb0b2241a2eb27a1342b06698e`.
Classifier SHA256
`c671cca2e3aca8e8e12d4a42528f5346277b16b04f7647dd698340ca6280e940`;
Rust bridge SHA256
`66a4ed7cd4bb45ca9dd7351406677aed7e1dcf40047bed829a53e562c157d63e`.
The observation exporter does not expose cleanup callbacks or ensures-entry
events. T02/T04 cannot be promoted from these projections; T06 has no new
machine-arithmetic correspondence. Keep all seven scope limits in the earlier
audit. The Lean model's valid T03 Boolean law is complemented, not replaced, by
concrete finite tests. Models/proofs/tests/evidence bindings solve different gaps.

### Native evidence: one current prerequisite fails

The existing recorded-only closeout command fails at current live-layout binding,
before its complete admission check finishes. Read-only enumeration finds **5 of17**
declared live inputs changed: m1f_adapter.rs and the SSA/runtime/semantic/type
library sources. The adapter diff includes identity-v2 and stricter mutation
reason handling; these changes predate this B10 slice. No input pin, production
source or frozen result was edited to make the checker pass.

This failure does not disprove the dated architecture experiments, but prevents
claiming a current successful native evidence replay. No native binary, optimizer,
OS-containment or platform test was executed here. The first handoff below is
therefore a real prerequisite for further native claims, not optional polishing.
Review the diff/impact, qualify the current source-to-SSA exporter against the
unchanged independent corpus, and rerun affected native cells where required.
Do not merely refresh hashes, rewrite historical observations or infer coverage
from six graph-interpreter observations. Broader record checks may reveal more
after this first binding gate; this pass does not claim otherwise.

### Alternatives and prioritized development handoff

Keep direct LLVM as the accepted reversible implementation route. MLIR can earn
its extra lowering/legalization layer on a real domain optimization; C/GCC remains
a distinct-code-generator control and measured compile-latency challenger.
Cranelift is a credible fast-backend candidate, not qualified for ANVL by its
presence inside Wasmtime. Wasm/Component, native embedding and freestanding
targets have distinct startup, ABI, runtime, trust and SDK requirements.
A verified compiler's theorem does not automatically cover ANVL translation;
P07's extra fault detection does not justify a mandatory general proof pipeline.

First-principles challenger: requirement-bound evidence combines exact current
operation observations, model assumptions and identities, leaving authority
outside the bundle. This review demonstrates two modest gains—classifying false
kills and exposing lost concrete values—but no novel proof theory, productivity
benefit or new unbounded production guarantee. A separately approved narrow
checker/Aeneas trial remains a candidate, not silently replaced by this harness.

| Priority / disposition | Owner, dependency and latest safe point | Acceptance probe | Approval and reopen trigger |
| --- | --- | --- | --- |
| First: requalify current native exporter inputs, retain historical evidence | B10/M3-001/003, five stale live-layout inputs, before any current native claim or continued adapter promotion | Diff/impact review; fresh current producer versus frozen independent SSA/observations, transport faults, changed source/target controls; then affected O0/optimized/native-layout cells and exact tool/SDK closure | Existing M3 authority; new ABI/tool/semantic choices require approval. Reopen for any live-input drift; never repin without executed evidence |
| Reuse classified failures and current concrete observations | B10/PROCESS-018, approved Decision0037 model and existing runtime APIs, before next mechanized promotion | Preserve eight intended theorem failures plus import/parser/wrong-theorem/stale-source controls; derive current operation fields, not stored labels; reject valid-flag/wrong-value cases | No new theorem scope. Integration into the aggregate must preserve frozen history; reopen on diagnostics, tool/model or exporter change |
| Retain tests plus bounded model proofs; defer broader proof scope | B10/B6/B7, Decision0037 amendment before numeric or operational theorem expansion | Same frozen operation: tests versus narrow sound checker versus supported implementation translation; weak laws, altered definitions, incorrect translation, actual omitted effects and annotation/maintenance/checking costs | New theorem/solver/Aeneas dependency needs owner approval. Reopen on a critical operation or useful guarantee unavailable from current tests, not theorem counts |
| Preserve conservative direct LLVM with C/GCC control | B10/M3-001/003/007, admitted SSA/private ABI and exact target toolchain | Actual source/ref/SSA/native O0 and optimized observations; signedness/shift-count/overflow/poison, unchosen effects and layout controls; do not count optimized success after raw UB | Decision0044 remains. Reopen for fidelity loss, compile-latency bottleneck or unmanageable domain optimizer; no universal backend ranking |
| Defer MLIR, fast baseline backend and checked search to measured consumers | B10/B2/B5, real numerical/parallel or edit-build workload and held-out programs | Same full semantics/resources; pass ablation, code growth, compile/startup/steady-state costs, transfer/scheduling, wrong-transform and unsupported-input controls; independent oracle outside search | Backend/tool/dependency/semantic changes need their gates. Reopen on measured bottleneck; Bend/Futhark/Chapel ideas do not establish an ANVL GPU runtime |
| Keep translation validation optional research, not default authority | B10/P04, current before/after IR and supported validator semantics, M3-007 | Baseline properties/differential/fuzzing versus checker; additional rare faults, equivalent formulations, unsupported loops/operations, timeout and actual machine-output boundary | New checker/dependency/public evidence format requires approval. Reopen on unique useful detection or stronger maintained guarantee; P07 proves only its template |
| Preserve target, debug, ABI, supply-chain and containment gates | B10/B7/B9, M3-003/004/005, M2 supported deployment and RELEASE-001 | Actual foreign client/layout/unwind/ownership, source line-variable-PC checks, cross-target execution, cold reproducibility and trust/OS enforcement; object generation alone is insufficient | Stable ABI/new target/hardening claims need approval and exact evidence. Reopen on SDK/OS/dependency/runtime changes |
| Decline proof-count/green-test equivalence to product correctness | B10/B8/B1, every claimed feature and independent release review | Requirements traced to source behavior and negative controls; retained failures, useful workloads, external reviewer and claim-by-claim trusted-base audit | No automatic certification or independent-review claim. Reopen when marketing/design text exceeds evidence; formal facts never supply missing requirements |

C3 is9/10 (B2 through B10). B1 accepted-core review and final C5 reconciliation
remain open. These results do not mark M3 implementation or PROCESS-018's broader
pre-existing work complete.
