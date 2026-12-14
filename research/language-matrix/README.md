# Language research and ANVL comparison

This is the live successor to the completed September 29 screening campaign.
The owner requested deeper coverage of all 49 catalogued language/families,
Lean, and the twelve queued candidates: the original **62-comparator** scope.
The owner added [Sun](../languages/sun.md), [Vx](../languages/vx.md) and
[Kaikai](../languages/kaikai.md) on 2026-10-05, then [Blood](../languages/blood.md)
on 2026-12-14. The [December reviews](../languages/README.md#december-reviews)
close those four screenings and cover [MoonBit](profiles/moonbit.md),
[Poly](profiles/poly.md), [Dada](profiles/dada.md) and [Austral](profiles/austral.md).
The [live roster](roster.json) now covers **70 comparators plus ANVL**.
Frozen campaign hashes, denominators and checkpoint 021 remain historical;
the dated dossiers record additions separately rather than inflating them.
The earlier Sun progress-ledger annotation could not be written; that frozen
62-subject ledger is deliberately unchanged here. Do not treat its roster
path/hash or counters as today's coverage. Generated views derive
current totals from the live owners. The [shared watch](../languages/watch.md)
screens upstream changes without granting implementation or support promotion.
The historical campaign remains complete within its original scope; it is not
relabelled as comprehensive research. The live **broad documentary** pass is
complete for the cited snapshots. Individual questions, release freshness
and executable comparisons remain separate; see the [coverage check](../languages/README.md#coverage-check).

The retained [comprehensive campaign](../../experiments/process-018/comparative-research-campaign.md)
reconciles these questions with historical, AI, architecture, ecosystem and
application registers. Its [progress ledger](../../experiments/process-018/comparative-research-progress.json)
tracks bounded assignments and accepted receipts, not duplicate feature facts.
Inherited classifications and explicit unknowns are not automatic proof of a
fresh campaign review.

Start with the [individual feature inventory](SUBFEATURES.md) for precise questions,
or the [broad matrix](MATRIX.md) for the 34 capability families. They show what other languages
document, ANVL's desired direction, its exact current bounded status, and remaining
implementation or evidence. Open a language profile for source-qualified cells,
design/implementation reasoning, tradeoffs, a worked boundary, alternatives,
ANVL lessons, a falsifying experiment, AI-native considerations and open questions.
Open an F01-F34 heading for the feature-first table: all languages' actual scoped
mechanisms and source references, alongside ANVL's desired/current/remaining view.

## Ownership and meaning

- [Roster](roster.json) owns the live review subjects; frozen campaign scope is
  separate. Additions require their own dated records. Grouped families must state
  dialect/version differences; Lean remains a verification companion.
- [Subfeature questions](subfeatures.json) break the existing F01-F34 groups into
  explicit, named questions. Keys such as `F04.singly_linked_list` are children of
  the existing F04 owner, not new normative rules, milestones or implementation tasks.
  Add a question when a real semantic distinction is missing; do not duplicate a
  mechanism under several names merely because different languages spell it differently.
- `details/<language>.json` owns precise comparator claims. Each grouped claim must
  actually support every named child, with the same source and stated limits.
  `S` references reuse the broad record's inspected material; `D` references are
  additional primary-source inspections with their own scope. Missing children
  are rendered **unknown**; they never inherit their parent's availability.
- [ANVL subfeature evidence](anvl-details.json) is this inventory's granular
  extension: exact individual intent, current scope, local source/test/authority
  references and remaining work. The F-row owner remains the family summary, not
  proof of every child. Keep both levels consistent when actual evidence changes;
  the generator cannot infer truth or acceptance by reading compiler code.
- `records/<language>.json` owns new source-qualified research, not ANVL support.
  Every F01-F34 cell has a scope note; unknown is not absent. Language, library,
  tooling and partial mechanisms remain distinct. Core/library symbols summarize
  only the named mechanism, never promise every item in a broad feature group.
- [ANVL direction](anvl-intent.json) summarizes existing desired outcomes and
  candidate/deferred choices. It does not approve new semantics or promise every
  comparator's mechanism. Review it against the existing comparison register.
- The [feature inventory](../language-feature-inventory-2026.md) owns ANVL current
  support; the [feature audit](../feature-design-evidence-audit-2026.md) owns gaps,
  comparisons and routes. The generator joins those owners without duplicating
  their current-state fields in the new research records.
- [PROCESS-018](../../tasks/PROCESS-018.json) and its
  [evidence](../../evidence/agent/PROCESS-018.json) own execution tracking.
  Language implementation and experiments stay with existing B/consumer owners.
- This successor's [validation record](../../experiments/process-018/language-matrix-validation.json)
  records generator TDD, cross-review corrections, upkeep checks and their limits.

A documented review is a scoped documentary deep dive, not knowledge of every
library, a compiler audit, external peer review or executed ANVL comparison.
Partial reviews retain material source/coverage gaps. Pending entries contain no
new conclusions. Execution in this successor starts at none; inherited probes
keep their original date, platform and limits. Source-review dates use UTC.
The coverage table counts unknown cells to make follow-up visible, not to score
languages. Zero unknown cells still does not prove adequate source depth.

## Using this to build ANVL

Start with the capability needed by the next real consumer, then open its feature
page. Read the mechanisms and limitations, not just the matrix symbols. Compare
the relevant alternatives under the existing B-batch route; several languages
may supply evidence for one experiment rather than separate implementations.

The ANVL section answers three different questions: what outcome we want, what
the existing evidence supports today, and what still needs a design choice,
implementation or qualification. Candidate and deferred directions are not
approved language features. Successful research does not change those labels.

Before changing code, take the language profiles' worked boundaries and proposed
experiments into the consumer's test plan. Freeze the independent expected
behavior, baseline, fault controls and measurements. Record the result with that
consumer, update the owning inventory/audit only when justified, and regenerate.
For example, [cleanup](features/f20.md), [effects and authority](features/f24.md),
[concurrency](features/f26.md), [recovery](features/f27.md) and
[AI-assisted workflows](features/f34.md) have interacting but distinct contracts;
support for one must not be used as evidence for another.

## Deep review acceptance

For each language, inspect authoritative semantics/design material and relevant
implementation or implementation-study evidence. Cover all 34 capability groups;
the notes must distinguish variants, standard libraries, third-party facilities,
unsupported mechanisms and remaining unknowns. Homepage-only/link-only research
cannot establish support or close a material design question.

Explain design rationale, strengths and costs, interactions, a concrete worked
failure/boundary case, credible alternatives and transferable ANVL lessons.
Include memory/runtime and compilation costs, security/authority and supply-chain
boundaries, interop/deployment, developer workflow and the
[AI-native contract](../../experiments/process-018/ai-native-contract.md).
Separate facts from hypotheses and performance/productivity claims from evidence.
Try an authoritative alternative when a source is inaccessible; retain unresolved
gaps rather than inventing absence or calling a document count completeness.

Route prospective lessons to existing F/P/B owners and name a baseline,
independent expected behavior, fault control, measurements, consumer trigger and
disposition/reopen condition. Similar features should share a comparison, not
spawn one implementation per language. Experiments, installations and new semantic
choices retain their existing authorization; source review is authorized here,
not adoption of all features.

## Campaign checkpoints

1. Freeze the roster and matrix representation; test the generator against missing,
   duplicated, orphaned, unsupported and stale records.
2. Review all languages in disjoint systems, application and functional/historical
   groups. Read sources before classifying cells; save partial work with real gaps.
3. Integrate the complete records, challenge broad/absent/AI cells and reconcile
   overlap with ANVL's current inventory and existing experiments.
4. Generate and verify readable views. Report documentary, unknown/partial and
   execution status separately; do not announce every deep dive complete while
   material reviews remain partial.
5. Carry findings into upcoming consumer decisions. Do not make all experiments
   prerequisites for developer alpha or silently reopen accepted semantics.

## Updating and checking

Use the repository's Python 3 runtime; the generator uses only the standard
library. From the repository root:

```powershell
python -B tools/test_language_matrix.py
python -B tools/language_matrix.py --summary
python -B tools/language_matrix.py --write
python -B tools/language_matrix.py --check
python -B tools/language_matrix.py --check --require-documented
pwsh -NoProfile -File tools/design-check.ps1 -RecordReview
```

Use `python3` on hosts where that is the Python command. `--summary` reads
validated owner records and separates classified, explicit-unknown and unreviewed
counts; it does not check generated freshness or infer investigation quality or
completion. The strict documentary check deliberately fails while any record is
partial or pending. An ordinary
freshness pass permits an accurately reported open gap; it does not certify the
research. Neither checker fetches URLs, interprets scientific claims, launches
language runtimes or decides adoption.

Update records and owning ANVL documents first, then regenerate and review diffs.
Generated profiles and matrix must not be hand-edited. Preserve frozen results and
older source dates; add current evidence rather than refreshing historical claims.
No new external dependency, feature-ID system or language completion percentage
is introduced.

## Reading individual features

The detailed views cover basics such as binding mutability, initialization,
loop forms, fixed arrays and singly/doubly/intrusive lists, alongside advanced
type relations, ownership, effects, continuations, concurrency, recovery,
metaprogramming, tooling, delivery and AI workflows. Each question defines what
counts: a name like `List` does not establish a linked representation; a
reference to Unicode does not establish grapheme operations; a retry mechanism
does not prove self-stabilization.

| Availability | Meaning within the cited version and implementation |
| --- | --- |
| language | Source-language construct or semantic rule |
| standard_library | Named standard-library mechanism, not necessarily syntax |
| platform_api | Named runtime, browser or operating-system API outside the portable language library; record the host and version |
| third_party | Named external library or package, with its own dependencies |
| tooling | Compiler, editor, build or other tool support |
| constructible | A documented user-written construction, not hypothetical Turing completeness |
| partial | Restricted, experimental, specification-only or otherwise conditional mechanism; read the note |
| absent | Explicitly sourced absence in the stated scope, not a failed search |
| unknown | This exact question has not been established by the inspected material |
| not_applicable | Sourced reason this question does not apply in the stated scope |

ANVL keeps two separate axes. **Intent** is retain, candidate, deferred,
unselected or exclude. **Current evidence** is bounded, specified, deferred,
unassessed or excluded. Excluded records an existing deliberate Core-0 boundary
(such as forbidden active-path shadowing), not implementation work to add later.
Bounded means a named implementation plus a test witness at its stated scope;
this research pass inspects those witnesses rather than executing them anew.
Specified includes authority/layer evidence and does not promise source lowering.
An existing family direction is shown alongside these axes but does not choose
every individual mechanism. Unknown/unassessed is not a claim of absent code.

Use a feature page to compare one exact question across the live roster, or a
language page to inspect all questions for that subject. ANVL's page records
remaining work and links exact evidence. Research classifications include absent
and partial cells; they are not feature counts, language rankings or proof of
an exhaustive deep dive. The broad documentary review status is separate from
granular coverage, and zero unknowns would still not certify research adequacy.

## Language and library boundaries

The inventory covers capabilities programmers need, not only language syntax.
Where a capability belongs depends on the particular language, distribution and
target. An import statement is not the dividing line: an always-available function
can be a library API, while an imported module can ship in the standard library.

| Layer | What it means here | How to record it |
| --- | --- | --- |
| Language core | Syntax and semantic rules such as loops, bindings or checked effects | `language`, with the exact language/version rule |
| Standard library | APIs standardized with, or documented as part of, the selected language distribution | `standard_library`, naming the API, distribution and optional/target limits |
| Runtime or platform | Services supplied by a named host rather than the portable language contract | `platform_api`, naming the runtime, browser or OS and its version |
| Ecosystem library | A separately selected external dependency | `third_party` for third-party packages; name the package, maintainer, version and installation boundary |
| Development tool | Something used to build, format, test, debug or package programs | `tooling`, not an API automatically available to the running program |
| Application construction | Code the programmer must write using lower-level mechanisms | `constructible` only with an inspected construction; expressibility alone is not a supplied library |

These labels describe the demonstrated mechanism, not every way to achieve the
capability. A separately installed first-party package is not automatically a
standard library, and must not be mislabeled third-party. Until its distribution
boundary fits an existing category precisely, use `partial` with a named provider
and explanation. Record alternative providers in the scope note rather than
changing the meaning of a feature to fit the category.

Framework is a different distinction: it describes how much application structure
a library supplies or controls. A framework can be first- or third-party; it is
not a language feature merely because it handles routing, dependency injection
or persistence. Likewise, being bundled does not prove portability, safety,
production suitability or that no external system library is required.

For concrete examples, Python documents its [standard library](https://docs.python.org/3/library/)
separately from its language reference, including optional distribution components.
Its built-in [sorting APIs](https://docs.python.org/3/howto/sorting.html) need no import.
Go documents [net/http](https://pkg.go.dev/net/http) as a standard-library package.
JavaScript's [Node fetch](https://nodejs.org/api/globals.html#fetch) is a host-supplied
implementation of the separately specified [Fetch API](https://fetch.spec.whatwg.org/).
These distinctions are recorded in the detailed Go, Python, Rust and JavaScript
profiles; they are examples, not completed coverage for all comparators.

## Library capability coverage

Library operations are children of the existing feature owners, not a second
library registry. Broad entries such as `F30.http` remain summaries; they do not
answer the new client/server or policy questions automatically.

| Area | Questions to compare | Existing owner |
| --- | --- | --- |
| Collections and algorithms | In-place versus copied sorting, stable versus unstable sorting, keys/comparators, linear/binary search, insertion boundaries, partition, selection and deduplication | [F04](detail-features/f04.md) |
| Text and numbers | Substring search, split/join, encoding, numeric conversion, collation, math and statistics | [F05](detail-features/f05.md), [F06](detail-features/f06.md) |
| Sequence processing | Map, filter and fold, alongside iteration/laziness/cleanup | [F08](detail-features/f08.md) |
| Files and processes | Buffered IO, paths, directory walking, temporary resources, atomic replacement, watching, command-line parsing and subprocess streams | [F30](detail-features/f30.md) |
| Networking | TCP/UDP, DNS, URL handling, TLS, HTTP client/server, streaming, pooling, deadlines, redirects, cookies and WebSockets | [F30](detail-features/f30.md) |
| Data and services | Existing JSON plus CSV/XML/TOML, compression/archives, database interfaces versus embedded engines/transactions, clocks/time zones, randomness, hashing and metrics | [F30](detail-features/f30.md) |

For each classified operation, identify its API/provider and version, installation
and target requirements, behavior on invalid input, authority, failure/cleanup
contract and relevant memory/runtime guarantees. A capability label alone is not
a claim that all these dimensions have been qualified; leave uninspected aspects
explicit in the scope note. Apply existing F19-F27 ownership, resource, effect,
concurrency and recovery questions to the operation instead of duplicating them.
Examples of important boundaries are stable sort versus equal-key reordering,
in-place mutation versus zero allocation, sorted input versus arbitrary input,
HTTP client versus server, per-operation timeout versus whole-request deadline,
and atomic file replacement versus crash durability. Source-backed API availability
and actual performance measurements remain different evidence.

ANVL's [current feature owner](../language-feature-inventory-2026.md) still reports
bounded arrays and host operations, not a supported general-purpose library suite.
The new questions appear in [ANVL's detailed view](detail-profiles/anvl.md) as
unselected/unassessed unless separate local evidence establishes otherwise.
Adding a question does not approve an API, dependency or standard-library placement.
Use existing F04/F08/F30 consumer routes to select a minimal real workload, compare
API contracts and providers, and test boundary cases before making that choice.
For example, a sorting probe needs empty/duplicate inputs, ordering properties
and measured allocation; an HTTP probe needs a controlled server plus timeout,
redirect, malformed/oversized-body and interrupted-cleanup cases. These are proposed
qualification checks, not experiments executed in this inventory update.

## Keeping granular research current

Completion is scoped to the cited version and the [review criteria](#deep-review-acceptance).
Use the existing `documented_review` state for a completed documentary review,
including explicit limits. A new release is a reason to check affected rows,
not automatic invalidation or promotion. Preserve dated sources, add the
new source and identify the rows it supersedes. If a change undermines a
material conclusion and cannot yet be reconciled, use `partial_review`
with the conflict and a concrete reopening condition. New projects join via
the roster, source and detail records, language index and [watch](../languages/watch.md).
Do not replace snapshot dates on the strength of a release listing alone.

1. Review the question's exact meaning and source version. Check the mechanism,
   limitations and a counterexample before adding a classified claim. Preserve
   unknowns for inaccessible or insufficient evidence.
2. Update the owning detail record; reuse existing sources where they genuinely
   establish that exact claim. Split grouped claims when behavior or evidence differs.
3. For ANVL, inspect the accepted authority, current code and independent test
   witness. Record the actual path/backend limits and remaining work; do not
   automatically select a comparator's feature. Reconcile the family summary
   only if its current wording is no longer accurate.
4. Route a useful gap through the existing F/P/B consumer comparison. Prioritize
   the next real application; the research backlog is not a requirement to add
   every feature or finish all comparisons before developer alpha.
5. Run the existing tests, generator and documentation cascade. Normal checks
   reject missing records, duplicate/unknown child IDs, unsourced classifications,
   invalid local evidence and stale views, while permitting honestly open research.
   `--require-classified` additionally rejects any unknown comparator child;
   `--require-documented` separately checks the broad review state. Neither is
   a source-truth, design-quality, ANVL feature-completion or release certificate.

The scope and validation for this refinement are recorded in the
[granularity checkpoint](../../experiments/process-018/language-granularity-validation.json).
The later [library expansion checkpoint](../../experiments/process-018/library-inventory-validation.json)
records the additional questions, provider distinction, scoped source examples
and generator checks without changing the earlier checkpoint's historical counts.
