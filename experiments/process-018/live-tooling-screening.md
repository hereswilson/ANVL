# Live tooling, incomplete programs and stable identities

PROCESS-018 C1 checkpoint, 2026-09-29. Selected-mechanism review of
[Racket](../../research/languages/racket.md),
[Pharo/Smalltalk](../../research/languages/pharo-smalltalk.md),
[Hazel](../../research/languages/hazel.md) and
[Unison](../../research/languages/unison.md). Their records own source scope,
versions, contrary evidence and limits. This is not a new editor/runtime plan.

## Boundaries and common questions

Reuse RI-TYPED-STAGING, RI-LIVE-ENVIRONMENT, RI-HYPERTEXT-PROVENANCE,
HC-ASSUMPTION-MAINTENANCE and HC-VIEW-UPDATE in the existing historical portfolio.
Scheme's hygiene, Interlisp's assistive history, Self's invalidation, Julia's code
visibility and ANVL's checked transactions provide overlapping comparisons.
These mechanisms differ in authority, execution and identity; one UI does not
make them equivalent. The following are our worked cases, not foreign executions.

| Interaction / stipulated example | Independent discriminator | Existing owner |
| --- | --- | --- |
| Expansion versus lexical scope and work | A caller binds a temporary-like name; expansion must preserve the caller's reference. A capture-free expansion that evaluates an effectful input twice can still be wrong. | B3/B6/B8/B9: compare library, generated code and bounded syntax extension under the same evaluation/effect contract; count work and inspect source mappings. |
| Analysis versus executing inspector output | A generated display/exception value has a printer that performs an effect. Rendering it in a trusted host could cross the very boundary the evaluator enforces. | B7/B8/B10: prefer bounded data-only output; check rendering/inspection as well as evaluation. No arbitrary foreign object is trusted because it arrived as a diagnostic. |
| Live source versus retained state | Change initialization from increment-by-1 to increment-by-2, while an existing object still retains the old closure. New source plus old state is not the same as a clean rebuild. | B8/B9/B10: declare migration/reset/retention, compare warm and cold observations, and reject stale state or unauthorized mutation. A debugger restart does not undo an external write. |
| Completion versus intent | Two u8 literals both typecheck but satisfy different intended answers. Filling one hole does not complete a second unresolved function. | B8/P01/P09: retain explicit ambiguity and build-hole rejection; use hidden behavioral expectations, not only checker acceptance, for productivity scoring. |
| Incomplete syntax versus automatic repair | An unfinished compound edit admits several delimiter/operator placements. Showing an assumption is useful only if the user can distinguish, revise or dismiss it without accidentally accepting changed semantics. | B1/B8/P02/P09: compare ordinary diagnostics, a read-only obligation view and richer materialized repair. Include deletion/reordering tasks, not only left-to-right insertion. New grammar/editor authority still needs approval. |
| Identity versus behavioral compatibility | Renaming a local binding may preserve semantic identity; replacing a dependency with a same-typed function that adds 2 instead of 1 does not preserve behavior. | B4/B8/B9: separate names, declaration identity, content, runtime/configuration and authorization. Include valid rename, rejected stale proof and a type-preserving behavioral regression. |

## Prioritized handoff, not another backlog

| Disposition / owner / trigger | Baseline, alternative and improvement hypothesis | Prerequisite, acceptance and reopen |
| --- | --- | --- |
| Retain/reuse now, B8: incomplete-analysis/build separation | Current checked candidate and immutable snapshot flow versus bare suggested text. A source-bound type/effect/obligation slice is a candidate improvement, not new execution authority. | Inspect/replay current hole checks below. Every accepted build must be complete, edits exact and analysis read-only. Reopen immediately on a current contract counterexample; richer views need their normal API gate. |
| Compare at P01/P09 context gate, B8 | Realistic lexical/search context, compiler-selected context and a combined bounded view; include no-extra-context only as a lower control. | Frozen tasks with identical model/tutorial/budget and held-out behavior, plus same-name confounders, stale/wrong contexts and tasks with no useful helper. Charge retrieval, repair rounds, tokens and time. Stop for authority/snapshot failure before productivity scoring; no new model usage or API expansion assumed here. Reopen for measured failures or a new real task distribution. |
| Library/generated code first, B6/B8/B9 | Ordinary validation library, checked generated source and a scoped notation extension; synthesized expansion/phase provenance only if it improves diagnosis. | Same byte/record/effect contract; name capture, duplicate work, denied build I/O, malformed expansion and resource exhaustion controls. Preserve accepted constant-engine restrictions. Macro/core syntax, build authority and dependencies require approval; reopen on demonstrated repetition or diagnostic loss. |
| Rebuild/restart first, B8/B9/B10 and RI-LIVE-ENVIRONMENT | Text build/restart, identity-bound incremental rebuild, replayable isolated live session. A state-generation/receipt view is the synthesized candidate. | Freeze source/runtime/configuration/capabilities, capture policy and observable result. Cold replay, retained closure, dependent edit and denied production mutation must distinguish candidates. Measure latency, retained memory and repair cost only afterward. No live machine-code patch or image runtime approval; reopen on a concrete interactive workload. |
| Retain current identities, B4/B8/B9 | Name plus versioned content baseline, content-addressed definitions and an inspectable migration map that preserves authority separately. | Pin identity rules, trusted producer/configuration and compatibility policy. Valid renames and two coexisting versions must work as declared; stale dependency/approval and changed same-typed behavior must be caught. Storage/namespace/type rules require approval; reopen on real upgrade churn or identity collision/misclassification. |

Reject extra machinery when an ordinary library, explicit edit or existing
diagnostic gives the same benefit. Current protocol fields are feasible experiment
inputs; future live runtimes are not a reason to defer every B8 comparison.
No borrowed syntax or upstream headline performance figure is an ANVL result.

## Bounded current-service replay registration

Frozen before replay, 2026-09-29. Reuse three existing production-service tests;
no implementation change, new TDD cycle, foreign run or model-productivity trial.

- Rust 1.96.0, commit ac68faa20c58cbccd01ee7208bf3b6e93a7d7f96,
  x86_64-pc-windows-msvc, LLVM 22.1.2; repository debug test profile.
- Command: `cargo test --locked --offline -p anvl-service --test protocol_service
  -- --exact --test-threads=1 --nocapture` followed by the three exact names below.
  One attempt, no network/install, fixture edits or pass-seeking retries. Expected
  exactly three selected tests pass, not a zero-test successful command.
- Supervised stop at 180 seconds for build/run; not a hard OS resource ceiling.
  Inspect output/counts and record elapsed time; no benchmark or RSS claim.
  Fixed in-memory input, one test thread; only ordinary Cargo build artifacts.
- Source binding: 261 sorted unique paths from `rg --files crates spec`, filtered
  to .rs/.toml/.json/.anvl, plus Cargo.toml, Cargo.lock and rust-toolchain.toml.
  Normalize separators to `/`, SHA256 each file, join `path:lowercase-sha256`
  with LF plus final LF and SHA256 the UTF-8 bytes. Root:
  `f34f3cd2ed1fb4032253c0f70eff9c4515f222fb0b2241a2eb27a1342b06698e`.
  Recheck after execution; this is not a hermetic environment manifest.
- Test source SHA256: `afcd963885734281c9da94d9beeee7e976630ba7906e3a753e280b95d3444a3a`.
  Cargo.lock SHA256: `4b09091d2f0655c3f8a1db24209c39280e522beb2d13d356417cb2f843a9c2af`.

| Exact existing test | Checked boundary and limit |
| --- | --- |
| `analysis_exposes_holes_without_accepting_a_build_and_cost_is_attributed` | Literal hole name, approximate analysis and build rejection; source byte count and nonzero work. This does not establish calibrated costs or productivity. |
| `typed_hole_candidates_are_individually_checked_and_remain_ambiguous` | Reconstruct proposed edits outside the service helper and admit them via the source build path at logical W32/W64; explicit unranked ambiguity. Leaving another hole yields no complete candidate and build rejection; filling both provides the positive counterpart. The paths share compiler components, so this is not independent type-system proof or intended-answer correctness. |
| `canonical_transcripts_and_context_are_deterministic` | Two fresh service instances produce equal bytes; exact nonempty responses, IDs, accepted parse and source/version binding prevent empty/error equality from passing. This is in-memory replay, not process/OS image replay. |

The tests were inspected before selection in
[protocol_service.rs](../../crates/anvl-service/tests/protocol_service.rs).
Prior [authority replay](interactive-screening.md) remains at its original scope;
this selection does not rerun its six tests. No editor, LLM or user approval UI is
exercised. No current Windows PATH command for racket/pharo/ucm was found; that
does not establish whole-machine absence or block local semantic-view research.

## Replay outcome

[Exact command/output and source recheck](live-tooling-results.txt): all three
selected tests passed, 35 others filtered out, one attempt. Supervised command
elapsed 6.369 seconds including Cargo work; test harness reported 0.04 seconds.
These are observations, not benchmark timings. Source root, test and lock hashes
were unchanged. Canonical transcript: 10,712 bytes, SHA256
`9d1cf2be2891207440e6b05f5e84e4e60b4afee641ebb0e69c685ed5d93dec03`.
Preregistration hash before this outcome append:
`5b552b043f64475e5bec004b470943447baa40ca75bb65cdae8645f811acdab8`.

Retain the current analysis/build/transaction split. This regression replay does
not score intended behavior of every candidate, AI usability or live execution.
C1 reaches 46/50 after integration; C3 remains 0/10 with full C2/C5 open.
