# Recovery, live development and small-system screening

2026-09-29, PROCESS-018 C1. Selected mechanisms in
[Common Lisp](../../research/languages/common-lisp.md),
[Scheme](../../research/languages/scheme.md),
[Interlisp](../../research/languages/interlisp.md),
[Self](../../research/languages/self.md) and
[Oberon](../../research/languages/oberon.md). Source facts, versions, inspected
sections and contrary evidence belong to those records. This dossier owns the
shared derived questions and current-service regression replay. It does not
approve new semantics, live patching, a JIT or a restart/continuation runtime.

## Distinguish the capabilities before combining them

These are our synthesis and worked counterexamples, not executed new features.

| Relationship | Worked boundary | Existing owner / consequence |
| --- | --- | --- |
| Failure description, recovery choice and permission to act are separate | A parser offers abort, skip or retry. Retrying after an external write can duplicate it; a well-typed choice neither grants write permission nor establishes idempotence. | B6/B8, F23/F24/F32/P02: retain explicit Result/effects and validated source transactions. Compare recovery suggestions as data before runtime control transfer. |
| Session assistance complements reproducible source; an image/history is not a complete rollback protocol | Two similarly named functions type-check but produce different answers. A high-confidence correction can be wrong. Undoing the first edit after a dependent second edit cannot blindly restore old bytes; external sends cannot simply be unsent. | B8/B9, RI-ASSISTIVE-ENVIRONMENT and RI-LIVE-ENVIRONMENT: keep preview, validation and authority separate. Require cold replay and dependent-edit rejection before making reproducibility claims. |
| Cleanup on exit is not the same as safe re-entry | Acquire a resource, capture control, leave and release it, then re-enter. Reusing the old handle is invalid; reacquisition or a rejected re-entry needs an explicit contract. A cleanup that itself fails also needs a precedence rule. | B3/B5/B6: extend existing callable/cleanup comparison, not a separate Lisp feature queue. Multishot control remains unselected. |
| Bounded tail-call space and preservation of all historical call frames can conflict | Mutual tail recursion at depth N should not silently retain N frames under a proper-tail-space promise. A debugger cannot also demand those frames be stored without accounting for that history elsewhere. | B1/B8/B10: specify source observations and resource guarantees before an optimizer/debugger commitment. Do not generalize historical Self implementation policy to all modern implementations. |
| Hygiene, static typing and explicit imports are complementary to authorization, not substitutes | A capture-free expansion can still generate an unauthorized write. A low-level import can make risk visible without containing it. | B6/B7/B9: preserve effect/host checks; generation, module loading and native calls need their existing authority boundaries. |
| Uniform message access and optimized live change introduce dependencies | Inline a provider, then change its definition: the old caller must not silently continue with an invalid assumption. A type profile that has seen two receivers is not proof that no third can occur. | B4/B8/B10: retain ordinary rebuild and accepted direct LLVM baseline. Before live optimization, test invalidation and guarded fallback, including megamorphic inputs. |
| A small compiler is useful only if the complete application remains practical | Removing a core abstraction may move equivalent complexity into every library and adapter. | B4/B7/B9: compare one complete two-provider port, compiler cost and application glue together; do not select a language mechanism by compiler LOC alone. |

Overlap routes reuse the current feature/batch audit. Interactive repair is not
runtime exception recovery, live execution is not process self-stabilization,
and rebuilding from source is not an image checkpoint. Their failure models and
permissions must remain explicit even when one UI presents them together.

## Bounded replay registration

Frozen before this replay, 2026-09-29. Reuse six **existing** production-service
tests rather than inventing a toy model of controls already implemented. This
is regression evidence for retained boundaries, not a fresh TDD cycle, comparison
of the five languages, test of a human approval UI or productivity experiment.

- Rust 1.96.0, commit `ac68faa20c58cbccd01ee7208bf3b6e93a7d7f96`, Windows
  `x86_64-pc-windows-msvc`, LLVM 22.1.2; repository debug test profile.
- `cargo test --locked --offline -p anvl-service --test protocol_service --
  --exact --test-threads=1` followed by the six full test names below.
  One attempt; no installs/network, production changes, fixture edits or retries
  to obtain a pass. If command/filter setup fails, record it before amending.
- Stop supervision at 180 seconds for build and run; record elapsed time and
  counts. This is not a hard OS resource cap or performance comparison. No memory
  or allocation result is claimed. No input search; fixed in-memory protocol
  cases, one test thread. Normal Cargo artifacts are the only execution writes.
- Expected: exactly six selected tests pass, not a zero-test successful command.
  Negative cases are already inside these tests. Do not call this a mutation
  score or independent external review.
- Input binding: 261 sorted unique paths from `rg --files crates spec`, filtered
  to `.rs/.toml/.json/.anvl`, plus `Cargo.toml`, `Cargo.lock` and
  `rust-toolchain.toml`. Normalize path separators to `/`; hash each file with
  SHA256; join `path:lowercase-sha256` lines with LF and a final LF; hash UTF-8.
  Root: `f34f3cd2ed1fb4032253c0f70eff9c4515f222fb0b2241a2eb27a1342b06698e`.
  Recheck after execution. This selected-source binding is not a hermetic build
  manifest for every environment/library input or a clean Git revision claim.
- Test source SHA256:
  `afcd963885734281c9da94d9beeee7e976630ba7906e3a753e280b95d3444a3a`.
  Cargo.lock SHA256:
  `4b09091d2f0655c3f8a1db24209c39280e522beb2d13d356417cb2f843a9c2af`.

| Existing test name | Independent observation / adversarial boundary |
| --- | --- |
| `proposal_and_validation_bind_an_exact_semantic_anchor_without_mutation` | Validation leaves base version/hash unchanged; expected candidate hash comes from an explicit source replacement, not the returned receipt. |
| `missing_authenticated_host_and_tampered_proposals_fail_closed` | Modified proposal identity and absent trusted host reject; base remains unchanged. |
| `approval_scope_lineage_time_and_revocation_mutations_fail_closed` | Sixteen reidentified grant-field mutations plus revocation and trusted-host epoch controls reject; check unchanged base. Reidentification exercises policy beyond a trivial bad hash. |
| `capability_delta_is_derived_from_checked_effects_not_annotations` | A pure-to-I/O call replacement exposes the added I/O requirement; an omitted declaration rejects. Declaring the effect is not granting authority. |
| `authorized_apply_is_atomic_single_use_and_replay_is_read_only` | Expected candidate bytes/generation, repeated-apply rejection, nonmutating replay and substituted-history rejection. |
| `recovery_restart_with_new_host_epoch_rejects_old_approvals` | An old grant rejects for both claimed epochs after the trusted host advances its epoch; base remains unchanged. The service does not mint authority or prove durable revocation storage. |

Tests use production framed service entry points with in-memory inputs and a
trusted test-host authority. They do not authenticate a real human, exercise a
filesystem journal, implement undo for arbitrary effects or test live machine-code
replacement. Their passing results cannot close those wider obligations.

## Actionable comparisons and gates

PROCESS-018 owns screening; existing B batches own development. Priorities below
are incremental C5 handoff, not new tasks or approvals.

1. **Retain/reuse now:** proposal/validation/approval/application separation and
   accepted effect checks. The registered replay checks the current path. Reopen
   immediately on an accepted-contract counterexample; do not infer a redesign
   merely from another system's automatic correction.
2. **Compare before recovery/tooling API freeze (B6/B8, P02):** explicit error plus
   manual edit baseline, explicit library recovery choice, and a synthesized
   data-only repair proposal with preconditions and freshly checked permission.
   Same malformed record, ambiguous near-match, stale base, effectful retry,
   cancellation and dependent second edit. Literal output/event traces and
   unchanged-state expectations are oracles. Wrong controls auto-accept a near
   match, reuse a stale grant, double an external event or silently change effects.
   Stop on any authority/contract mismatch; measure total verified repair effort,
   false suggestions, retained state and latency only among correct candidates.
3. **Compare before control/cleanup ABI freeze (B3/B5/B6):** ordinary loop+Result,
   scoped cleanup, and an explicitly one-shot resumable operation. Multishot
   re-entry is a separate candidate only if a real consumer needs it. Freeze
   acquire/fail/release/re-enter and cleanup-failure traces; reject use-after-close,
   double release and untracked effect repetition. Count retained resources and
   rejected valid programs, not just concise syntax.
4. **Compare before optimized debugging/live-state claims (B8/B10):** rebuild and
   restart baseline, identity-bound incremental rebuild, and isolated replayable
   live state. Change an inlined provider and replay from a cold process; inject
   stale code, a new receiver type and a tail-recursive workload. Require the
   declared observation contract, then measure debug metadata, invalidation cost,
   stack/heap retention and recovery time. JIT/deoptimization is not required by
   this screening and needs an actual consumer plus architecture approval.
5. **Reuse module boundaries first (B4/B7/B9):** two providers, a representation
   change and restricted low-level adapter. Compare compiler plus app/glue cost;
   reject leaked private state and unauthorized module-initialization effects.
   Reopen richer abstraction only when an equal-contract port exposes a gap.

Items 2-5 are **unexecuted comparison outlines, not preregistrations**. At their
consumer gate freeze actual supported implementations, source revision, corpus,
target, numeric time/memory/sample budgets and attempts. They require admitted
candidate semantics (and separately scoped agent trials for effort measurements).
Missing prerequisites do not justify a positive benefit claim or blanket research
closure. Current source transactions are testable now, hence the selected replay.

## Results

Executed once, without fixture or production edits: **6 passed, 0 failed, 32
filtered out**. Cargo build/run wall time was 9.1650995 seconds, within the
180-second supervised stop budget; libtest reported 0.16 seconds. Timing is a
run record, not a performance comparison. The 261-file selected-source root was
unchanged afterward. The preregistration before this result append had SHA256
`b2fc8077dd14455e5ec2123abfc6a64545515c588158a2b697aa2be48553cf6b`.
Exact command/output is retained in [the transcript](interactive-screening-results.txt).

This supports retaining the existing checked transaction/effect/authority path
as the comparison baseline. It does not measure automatic repair quality,
arbitrary-effect undo, cold image reconstruction, native-code invalidation,
continuations or optimized debugging. No five-language execution, performance
winner or B-batch deep-review closure follows. Deeper proposed changes remain
subject to the named inputs, consumer and approval gates.
