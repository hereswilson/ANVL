# Unison

C1 selected-mechanism screening: 2026-09-29. Selected rolling official identity,
type and library-upgrade documentation; no UCM/compiler/runtime execution.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

- [Content-addressed definitions](https://www.unison-lang.org/docs/the-big-idea/):
  names are metadata separate from definition hashes, and dependencies are
  referenced by hash. Coexisting library versions need not fight for one name;
  conversion between distinct versioned types is still explicit work.
- [Unique types](https://www.unison-lang.org/docs/language-reference/unique-types/):
  structural hashing can identify differently named but same-shaped types.
  Generated unique identity distinguishes domains whose shapes coincide.
  Identity is not simply a textual name comparison.
- [Library upgrade workflow](https://www.unison-lang.org/docs/usage-topics/workflow-how-tos/update-dependency-lib-install/):
  a temporary branch holds an upgrade; impacted definitions can require repair
  before completion. Content-addressing does not eliminate migration work.
  Older patch-based organization documentation is labelled deprecated; this
  record does not transplant those older commands into the current workflow.

**Boundary/inference:** identical content is not arbitrary semantic equivalence,
authorization, artifact authenticity or compatible behavior. A function may
retain its type while changing its answer; caches also need relevant compiler/
runtime/configuration and trust assumptions. These docs are not a supply-chain,
distributed-system or hash-algorithm security audit.

## ANVL hypothesis and overlap

F18/F31/F32/F34; B4/B8/B9/B10, P03/P05. Reuse
[obligation identity](../../experiments/obligation-identity-001/research.json),
[semantic graph research](../../experiments/semantic-graph-001/research.json)
and the [shared comparison](../../experiments/process-018/live-tooling-screening.md).
RI-HYPERTEXT-PROVENANCE and HC-ASSUMPTION-MAINTENANCE supply historical links.
Pharo/Interlisp histories and current ANVL content/lineage bindings are complements,
not reasons to replace accepted identity rules.

**Hypothesis:** a source-bound migration/dependency view can reduce upgrade churn
without making names, content and authority interchangeable. Compare current
name/versioned-content behavior, definition-addressed selection and a checked
migration map. Test valid renames, same-shaped distinct domains, coexisting
versions, same-typed changed behavior, stale evidence and revoked permission.
A structurally valid or type-preserving replacement must still meet the promised
behavior and authority contract.

**Disposition/owner:** retain accepted semantic/content identity; compare at B9
package or B8 persistent-analysis migration gate, B4 for type/API compatibility.
Prerequisites: identity/caching policy, pinned toolchain and relevant configuration,
migration contract and independent expected behavior. Measure invalidation,
storage, compatibility repair and diagnostics after correctness. Durable identity,
remote execution and namespace/type changes require approval; reopen for concrete
upgrade churn, stale-cache acceptance or unauthorized substitution.

## Remaining evidence

No storage/runtime compatibility, cost or cloud-execution qualification. New
documentation does not invalidate frozen ANVL identity decisions. Current receipt
and stale-snapshot tests can inform C3 before a package manager exists; a renamed
toy AST is not a complete Unison comparison.

## B9 follow-through

The [finite B9 review](../../experiments/process-018/package-identity-review.md)
tests eight real ANVL source snapshots and four key policies: same-interface
changed behavior defeats interface-only reuse. Exact ANVL subjects distinguish
renaming, unlike Unison's names-as-metadata model; that accepted difference is
preserved. Six current component replays separately check package/source/authority
boundaries. Staged upgrades remain a useful workflow hypothesis, not a measured
UCM comparison, integrated package transaction or automatic compatibility claim.

## 2026-10-12 check

Version context corrected in the record: Unison 1.0 shipped in Nov 2025
(official 1.0 page; `release/1.0.0` dated 25 Nov), and the GitHub Releases
page now marks `release/1.3.0` (20 May) as Latest; the earlier 1.1.1 notes stay
as a pinned historical source. New detail claims: non-exhaustive matches are
rejected by the typechecker (fundamentals page; trunk Lower-Your-Guards
coverage checker), although the language-reference match page still says the
failure happens at run time; types are unique by default; the FAQ still answers
"not yet" for type classes / bounded polymorphism. The statements above in this
note need no correction. Unison Share API pages (for `Universal` equality and
ordering, List/Map details) were rate-limited during this check and were not
read. No execution.
