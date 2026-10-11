# Implementation migration lessons for ANVL

PROCESS-018, 2026-09-25. Research and planning, not authority or new qualification.
The owner requested application of the Copilot discussion and six supplied links.
Reviewed those accounts, a later TypeScript release account, and three additional
primary-source cases. This is a purposeful comparison, not an exhaustive survey,
independent replication, current vulnerability audit or language popularity vote.

## Source comparison

Dates below are publication dates; findings describe the reported project and
version. Performance and productivity observations are author reports, not ANVL
results or controlled language comparisons. Maintainer statements are distinguished
from community comments. No article's example implementation is copied here.

| Account | Reported motivation, approach and result | Limit / lesson to carry forward |
| --- | --- | --- |
| [GitHub Copilot runtime](https://github.blog/ai-and-ml/generative-ai/migrating-the-github-copilot-runtime-to-rust-using-copilot/), 2026-09-16, updated 09-23 | Rust library, C ABI and incremental replacement supported embedding and predictable costs. Lifecycle, compatibility and agent-oracle mistakes survived compilation. | An agent runtime is not a language VM. Separate semantic, lifecycle and memory checks; reported system speedups do not isolate the language change. |
| [Bun](https://bun.com/blog/bun-in-rust), 2026-07-08 | Zig-to-Rust whole-port strategy retained architecture and a language-independent suite. Ownership mapping, small pilots and adversarial review preceded broader translation. Release-only and foreign-lifetime regressions still occurred. | Whole-port avoided temporary integration costs here, unlike the incremental accounts. Stronger types do not prove a translated protocol correct; AI scale and merge completion are not release qualification. |
| [Turborepo: why](https://vercel.com/blog/turborepo-migration-go-rust), 2023-03-07 | Rust fit evolving platform requirements, native integration and reuse with Turbopack better than the original Go choice. | This is changed product fit, not a universal Go/Rust ranking. Include platform-specific behavior, ecosystem reuse and maintenance in the comparison. |
| [Turborepo: how](https://vercel.com/blog/how-turborepo-is-porting-from-go-to-rust), 2023-07-21 | Incremental migration preserved behavior while shipping. A serialized boundary simplified bridging; Windows toolchain and Alpine libc complications forced adjustments, including a two-binary bridge. | An in-process bridge can lose to a process boundary on delivery cost. Test the actual linker/libc/SDK combination and observable CLI behavior, not just a language's advertised portability. |
| [TypeScript native-port announcement](https://devblogs.microsoft.com/typescript/typescript-native-port/), 2025-03-11 | Proposed Go-based compiler/tooling with substantially faster checking and editor startup; staged coexistence supported transition. | Initial measurements and timelines were preliminary. Faster type checking does not imply faster emitted JavaScript. Track compiler, editor and application performance separately. |
| [TypeScript maintainer: Why Go?](https://github.com/microsoft/typescript-go/discussions/411), 2025-03-05 | Multiple alternatives were investigated. Go's structural fit, mutable graphs and managed memory favored a faithful port; direct JavaScript API interop was a tradeoff. | The maintainer's opening rationale is the source, not thread-wide consensus. Existing architecture and porting effort matter; this is a counterexample to choosing Rust automatically. |
| [TypeScript 7.0 release](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/), 2026-07-08 | Reports delivered native tooling, explicit parallelism and optimizations. At that release, programmatic API consumers still needed compatibility paths. Worker controls expose speed/memory tradeoffs and possible checker-order sensitivity. | Later evidence replaces the original forecast. Feature/API compatibility is a separate exit from compiler speed. ANVL must not import order-dependent semantic results as acceptable. |
| [Architecture Weekly commentary](https://www.architecture-weekly.com/p/typescript-migrates-to-go-whats-really), 2025-03-24, secondary | Encourages workload analysis and scrutiny of headline speedups; discusses possible concurrency and ecosystem consequences. | Useful questions, not evidence of Microsoft's internal reasoning. Do not adopt speculative port-generation claims or infer that changing language automatically parallelizes sequential code; use the primary accounts above. |
| [Discord read states](https://discord.com/blog/why-discord-is-switching-from-go-to-rust), 2020-02-04 | A long-lived cache suffered GC-related latency in the tested historical Go versions. Rust, subsequent optimizations, load tests and rollout addressed that service's needs. | Contrast its tail-latency workload with TypeScript's batch compiler. Not evidence against today's Go collector generally; cache sizing and implementation changes confound a language-only comparison. |
| [Dropbox Nucleus](https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine), 2020-03-09 | A deficient data model motivated redesign after incremental work. Stronger invariants and a deterministic control thread enabled seeded simulation of schedules and failures. | A rewrite can be justified by an unfixable model, not merely unattractive code. Fixed-input reproducibility and state invariants make testing useful; simulation coverage is still bounded. |
| [Cloudflare Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/), 2022-09-14 | Rust accompanied a redesigned proxy with shared connection pools. Connection reuse, fewer handshakes and fewer boundary copies contributed to gains. | Architecture and avoided work can dominate instruction speed. Compare an optimized incumbent and equivalent workload before attributing improvement to a language or scheduler. |

## Reconciled conclusions

### Language-selection outcomes, not only migration technique

The [industry language-selection requirements](../../research/feature-comparison-and-prospects-2026.md)
are the owning capability map for this research. They translate what attracted
these teams into ANVL targets: cleanup/safety, expressive data and graphs,
native costs, library embedding/interop, concurrency, latency, platform APIs,
reusable packages and developer experience. Each maps to existing F-IDs, current
gaps and a source-level acceptance workload. The map includes Go's graph ergonomics
as well as Rust's strengths; research about running a port is not feature delivery.

### Engineering implications

These are ANVL engineering judgments informed by the cases, not claims made by
all authors or newly accepted language rules.

1. **Choose against a workload and bottleneck, not a winner's name.** Keep Rust
   Stage-0 and the accepted direct-LLVM direction. A compiler's phase-lifetime
   graph, a long-lived cache, a CLI and an embedded library need different cost
   evidence. GC, ownership and arenas remain workload-specific candidates within
   the existing memory portfolio; this survey selects no new memory family.
2. **Separate a faithful replacement from an intentional redesign.** The former
   preserves the accepted observable contract; the latter needs an explicit
   hypothesis, compatibility plan and any required approval. Compare optimizing
   the incumbent, a bounded replacement and a larger rewrite before committing
   to the largest option. Big-bang can reduce bridging cost but delays integration
   feedback; incremental can ship early but adds temporary maintenance. Decision
   0046's incremental ANVL bootstrap path remains binding, not reopened by Bun.
3. **The reusable library is a product boundary, not a safety boundary.** Evaluate
   trusted in-process use separately from contained execution. CLI, editor and
   agent adapters should consume explicit contracts rather than become the core.
   Public ABI stability, runtime embedding and plugin support need real consumers;
   internal Rust/SSA layout is not the public interface. Native guest code still
   must not load into the compiler process under the accepted native plan.
4. **Compilation, memory safety, protocol correctness and complete behavior are
   different claims.** Tests must observe effects, failed paths, lifetime events
   and actual work. Preserve independent expectations; no placeholder, silent
   feature disablement, skipped assertion or normalized-away mismatch may close a
   port. A discovered inherited bug needs a minimized case and explicit disposition,
   not either unquestioning preservation or an undocumented semantic correction.
5. **AI expands search and review capacity, not authority.** Budget pilots using
   accepted results per total elapsed/model/review cost. Keep scoped ownership and
   one integration/build coordinator when agents are authorized. Separate-context
   challenge can expose mistakes but is not independent external assurance.
   Turn recurring defect classes into executable checks where practical; prompt
   changes alone are not an enforcement mechanism.
6. **Prove adoption paths as well as the engine.** Release/profile claims need
   compatible APIs, installation, target execution, diagnostics, resource behavior
   and a reversible transition. Do not borrow another project's headline ratios,
   agent counts, spending or production confidence as ANVL estimates. Freeze
   comparisons; distinguish language, algorithm, layout, parallelism, dependencies
   and build-option changes, or label the result a combined system comparison.

## Carry-forward map

Use the existing [feature/design batches](../../research/feature-design-evidence-audit-2026.md)
and [contribution checkpoints](../../CONTRIBUTING.md). B labels are routing labels,
not newly activated tasks. Each row below names its responsible checkpoint and
required evidence. Implementing trials remains pending; source review is complete
at the bounded scope above. Record results in the consuming task, not a new ledger.

| Responsible checkpoint / activation | Applied requirement or pending experiment | Evidence that could change the choice |
| --- | --- | --- |
| PROCESS-018 now; each subsequent migration slice | The contribution workflow adds a compact migration review using existing plans, TDD and oracle controls. | Reviewed behavioral inventory and passing unchanged independent cases, not a compiler-error count. Enforce at slice review; no automated adequacy claim. |
| LOG-003/004/005, next affected application batch | Preserve the frozen log contract through actual source and approved byte adapter: failure order, partial I/O, exact output and ordinary budgets. | Full contract-corpus replay plus representative debug/release and resource checks; fresh A1/P03 prerequisites. Kernel/model success cannot close the app. |
| B5/B6 with B7, before cleanup/shared/runtime interface freeze | The existing concurrency plan adds foreign-lifetime histories and batch-graph versus long-lived-cache workloads; compare suitable existing memory mechanisms, not all cells indiscriminately. | Independent cleanup/trace checks, reentrancy/cancel/close faults, peak and quiescent memory and tail latency; unsupported combinations excluded. FORMAL-001 and owner gates remain. |
| B7, first real embedding consumer, before public ABI approval | Compare contained/process adapter with narrow trusted in-process library. Trial serialized messages versus typed hot-path calls only if measured overhead matters. Specify allocator ownership, errors/unwind containment, callbacks, threading, shutdown and version negotiation. | Same payloads and authority; malformed/stale/reentrant calls, repeated create/use/close, transfer cost and host failures. At least two consumers with contrasting ownership/runtime models before claiming language-neutral usability; bindings do not qualify all SDKs. |
| B8, next compiler/editor/agent performance claim | Separate cold startup, repeated checks/invalidation, semantic-query latency, runtime cost and verified-task cost. Use existing recovery comparisons for stale state. | Fixed worker/input budgets, sequential control and repeatability across schedules; separate no-agent/no-extra-context controls. Faster builds alone cannot prove AI usefulness. |
| B9, M4/M5/MIG0 before replacement or distribution freeze | Pilot a dependency-ordered slice; record old/new mapping, compatibility exceptions, temporary bridge owner/removal trigger and fallback. Retain Rust bootstrap and independent oracles per Decision 0046. | Required Stage-2/3 and diverse-compilation evidence; reproducible offline builds, packaging, real declared targets, public-tool consumer parity and rollback. Do not translate the independent oracle into the production implementation. |
| B9/B10, dependency/toolchain upgrade or target claim | Compare total closure: transitive/build/native dependencies, SDK/linker/libc, provenance/license/advisories and build burden. Count alone is not risk; replacing a dependency must preserve its required behavior. | Actual pinned target builds/runs, ABI/layout errors, debug/release differences, artifact/compile/runtime/memory costs and unchanged safety checks. No new dependency audit or OS support is claimed here. |
| RELEASE-001, before public release | Preserve independent review and a staged release/recovery plan for the supported profiles. | Real consumer qualification and recorded residual risks. Internal green tests, AI review or a merge are not certification. |

## Where ANVL can go beyond the precedents

Keep the existing prospective-feature comparisons, not new syntax promises:

- **P08/B5:** evaluate checked lifecycle transitions against an ordinary state
  enum on the *same* reentrant/cancelable protocol. Require detection of an illegal
  transition, useful diagnostics and acceptable annotation/runtime cost; discard
  the extra mechanism if it adds no distinct value.
- **P05/B9:** test whether existing semantic identities/effect traces and reversible
  receipts reduce missed changes during one real port versus ordinary tests and
  a porting checklist. Plant a missing behavior/stale identity, use an independent
  expectation and charge the additional tooling cost. No trusted automatic
  translation or general migration IR follows from this hypothesis.
- **P06/B8:** use existing recovery evidence for derived state first. Add seeded
  lifecycle fault histories only for a new consumer/fault model; require bounded
  recovery without replaying committed effects or inventing authority. Rebuilding
  compiler state is not proof that arbitrary application state self-stabilizes.

Freeze the smallest activated trial, baseline, budget and rejection condition in
its existing task before coding. Existing decisions already require this kind of
comparison; this note supplies concrete failure cases and triggers, not a mandate
to launch every experiment before finishing the accepted applications.

## Disposition and limits

Applied now: sourced comparison, workflow extension, application routing and
memory/concurrency preparation. No production change, benchmark, generated-code
campaign, new feature approval, commit or push. No evidence here requires undoing
an accepted ANVL choice. New results can reopen a choice through its existing gate.
The unfinished line-by-line audit and known P03 input-freshness blocker remain
separate work. Refresh time-sensitive sources and toolchain pins when a trial
activates; these cases are precedents, not permanent upstream guarantees.
