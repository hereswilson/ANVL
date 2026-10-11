# Representation, composition and behavioral-contract screening

2026-09-29, PROCESS-018 C1. Primary sources and access limits live in
[COBOL](../../research/languages/cobol.md), [Forth](../../research/languages/forth.md)
and [Eiffel](../../research/languages/eiffel.md). This source/derivation checkpoint
adds no compiler, runtime, language semantics or duplicate feature queue.

## Worked boundary cases

These are our **unexecuted mathematical/design counterexamples**, not programs
run in any of the three languages or evidence of a particular compiler bug.
They distinguish contracts to freeze before comparing implementations.

| Boundary | Independent expected distinction | Development consequence |
| --- | --- | --- |
| Decimal rounding | Exact 2.345 to two fractional digits: nearest-even gives 2.34; nearest-away gives 2.35. For -2.345 the answers are -2.34 and -2.35. | B2/F06: name scale, rounding and overflow; do not let a host's default conversion decide. Use decimal strings/scaled integers as independent input and expected data. |
| Rounding/range order | Exact 99.995 rounded to two fractional digits by either of those policies becomes 100.00, outside a receiver capped at 99.99. Truncation gives 99.99. | B2/B6: test the chosen rounding/range/failure sequence and preservation of the destination on failure. This is a candidate contract, not an imported COBOL-wide rule. |
| Equal values versus bytes | A logical 15 can be bytes `31 35` in an explicitly ASCII digit profile or `0F` in an unsigned one-byte profile. A raw overlay does not validate either interpretation. | B2/B7/B9/P07: distinguish value round-trip from exact byte compatibility; reject malformed/truncated/version-mismatched inputs before typed use. No production wire format is selected. |
| Stack shape versus meaning | A one-cell integer producer followed by a one-cell address consumer can balance counts while violating the consumer's contract. | B3/B6/B7: type, lifetime and effect labels must survive composition. A stack-effect comment alone cannot admit a call. |
| Recovery versus rollback | A routine writes 1 to shared state, then fails. Restoring control/stack depth does not itself restore that state to 0; a retry can perform the write or external effect again. | B5/B6: require exact cleanup/state/effect traces and a bounded retry policy. Compare explicit compensation/idempotence separately from rollback. |
| Substitution | A provider API admits x >= 0. A replacement requiring x > 0 rejects the formerly valid x=0. With an unchanged abstract `not full` guard, changing `full` still changes concrete admission. | B4/B9: test stable public promises and observable helper meanings, not merely unchanged signatures or text. Dynamic helper contracts and subtype/type-validity rules remain distinct. |
| Monitoring and views | A generated view can omit an inherited constraint, become stale, or describe checks disabled in the release build. | B6/B8/B10: bind view identity and check configuration; preserve input validation independently. A pretty contract view is not proof. |

ANVL's accepted checked arithmetic, source evaluation order, access model and
explicit effects remain authoritative. None of these cases justifies silently
adopting decimal primitives, Forth execution semantics, exceptions or classes.

## Prioritized comparisons and handoff

These are decision-ready **outlines**, not preregistrations: each named owner must
freeze the actual corpus, implementation identities and numerical budgets before
execution. The existing [batch audit](../../research/feature-design-evidence-audit-2026.md)
and [comparison register](../../research/feature-comparison-and-prospects-2026.md)
own scheduling and disposition; the table does not create per-language tasks.

| Order / disposition | Common workload and serious alternatives | Owner, prerequisite, acceptance / stop / reopen |
| --- | --- | --- |
| Reuse numeric and representation obligations now | One bounded amount/record conversion: scaled integers plus explicit checks; maintained decimal library; generated policy-bound adapter. Hold range, rounding, bytes and failure behavior equal. | B2/B7/P07, before publishing a numeric or adapter API. Freeze positive/negative ties, carry-overflow, malformed bytes, old/new schema pairs and destination-after-failure oracles. Correctness mismatch blocks timing. Measure copies, allocation, runtime and code/repair cost; reject an extra mechanism without consumer benefit. New dependency/semantics/ABI needs approval. Reopen on a real consumer or counterexample. |
| Reuse behavioral substitution and view evidence | Two bounded providers and valid/invalid clients: ordinary modules/composition; constrained interface; checker-derived behavioral view over the same authority. | B4/B8/B9/P03/P09 before interface/view freeze. Include x=0, changed helper predicate, narrowed accepted type, omitted inherited constraint and stale view. Preserve accepted clients and reject contract violations; count false rejection, check time and repair effort. Stop on lost observable guarantees or unauthorized inferred facts. Reopen on a real provider/version or view need; no class syntax assumed. |
| Reuse recovery/staging distinctions | Explicit Result and manual cleanup versus a library recovery choice; ordinary named calls versus a bounded generated pipeline view. | B3/B5/B6/B8, actual callable/cleanup/staging consumer. Freeze write-then-fail, partial acquisition, repeated effect, ambiguous composition and denied build-time host access. Exact state/effect traces and authority first, then cost. Reject unbounded retry/expansion or hidden authority; new control/runtime semantics require approval. Reopen on a demonstrated baseline limitation. |
| Defer foreign implementation qualification, not the questions | Pin a concrete GnuCOBOL/dialect, Forth system/environment or Eiffel compiler/check configuration only when a comparison needs their execution. | PROCESS-018/B2/B4/B7/B10: no compiler commands found on this Windows PATH for the checked names; absence is not a machine-wide inventory. No install authorized or attempted. Current Rust/ANVL contract probes do not depend on these installations. A historical low-footprint study and full Eiffel validity/null-safety review remain prerequisites for those narrower claims. |

The first-principles candidate is a **checker-bound contract view/adapter** over
existing semantics, not a new universal specification language. It must beat the
simple manual/library baseline on a real consumer and retain an independently
specified behavior oracle. If the needed information is not represented in the
checker, report that gap rather than inventing authoritative metadata.

## Evidence and completion boundary

No new runtime probe was selected for this C1 pass: replaying unrelated tests or
running a host-language truth table would not qualify decimal adapters, typed
composition or provider substitution. Their meaningful comparative execution
belongs to B2/B4/B6's deep review against actual consumer code. This does **not**
permit blanket C4 deferral: those owners must inspect current feasible Rust/ANVL
probes, freeze at least the selected discriminating cases and retain outcomes,
or name the concrete unsupported operation/approval needed for each candidate.

The catalogue now has its fixed 49 language/family entries plus Lean. Only 18/50
meet the campaign's new scoped screening standard. The other 32 records, all ten
decision-focused batch reviews and full interaction/handoff reconciliation remain
open. Documentation validation is retained separately; structural consistency does
not establish language-feature support or research completeness.

## B2 decision review — registered budget replay, 2026-09-29

The paragraphs above are the historical C1 checkpoint, not current campaign
counts. C1/C2 are now complete. B2/F04-F06 and the data part of F30 use LOG-003
as the immediate consumer; LOG-004 owns live I/O and LOG-005 qualification.
The [grouping study](array-screening.md#executed-b2-grouping-results) already
compares three equal-contract representations. This follow-through asks whether
the current ANVL decimal kernel fits its runtime budget, independently of the
physical-copy improvements measured earlier. It does not implement a parser.

Before execution, freeze this diagnostic replay:

- Reuse the exact `examples/log-analysis/kernel.anvl` source at 65536 elements;
  create an in-memory 32-element variant by replacing its three `65536` tokens.
  Same tokens, offsets, arithmetic and result contract; the smaller variant is a
  causal storage-size comparison, **not** a replacement for the 64 KiB LOG bound.
- Eight literal cases: `7` at [1,2) -> valid 7; u32 maximum -> valid maximum;
  u32 maximum+1 -> invalid 0; u64 maximum -> valid maximum; u64 maximum+1 ->
  invalid 0; reversed [2,1), empty [N,N) and beyond-end [N,N+1) -> invalid 0.
  Bytes outside the supplied token are 255. No host parser computes expectations.
- Both logical pointer widths, both buffer sizes, generous defaults and existing
  diagnostic limits (16M value elements/1 GiB cumulative value bytes): 64 cells,
  two engine executions each. Fresh checked compilation provides admitted inputs
  to the graph reference interpreter and SSA. Require full semantic agreement.
  Every diagnostic cell must complete with literal record fields; default cells
  may either do so or stop specifically at ValueElements, never produce a partial
  answer. Record which; do not assert the historical inefficiency must persist.
- Print reference audit transitions, cumulative elements and bytes per cell.
  These are logical counters, **not** live memory, allocations or throughput.
  The standalone harness is not the production source-origin wrapper. Separately
  replay the unchanged `log003_kernel` integration test through that wrapper.
- Negative control: change only the expected answer for `7` to `8`; require
  successful compilation followed by the labelled literal-oracle assertion.
  Setup failure or an arbitrary nonzero exit does not count as detection.
- Locked/offline existing Cargo dependencies only; use Cargo's reported rlib
  artifacts to compile the standalone harness. No dependency or production edits.
  Supervised budgets: 180s build, 60s harness compilation, 120s replay, 30s fault,
  180s integration replay; one normal and one fault attempt, at most two harness
  setup repairs, no expectation repair. Stop and record on a semantic mismatch.

This is validation-first instrumentation of existing behavior, not a new parser's
TDD cycle. The earlier parser and grouping TDD remain separately recorded.

### Stopped comparison and narrower follow-up registration

The original comparison **failed**, not passed: after one harness-only compile
repair (`new_with_admitted_input` returns a Result), 19 cells agreed. At cell 20,
W32/65536/default/u64max, reference stopped at ValueElements while SSA returned
the exact u64 maximum. Execution stopped as registered. The wrong-literal control
separately rejected 8 instead of 7 with the intended assertion (exit 101).
Keep that failure; do not change the default-profile agreement assertion.

Inspection explains an accounting distinction: reference `charge_shape` accumulates
every evaluated shape, including logical whole-array reads; SSA `live_value_limit`
counts values currently present in its frame/continuation maps. Same field names
and numeric ceilings are not the same work metric. Decision 0028 calls audit
counters nonsemantic and distinguishes incomplete evaluation from a language
result; Decisions 0030/0031 do not establish a shared weighted gas schedule.
Thus this is evidence against **interchangeable budget profiles**, not yet evidence
of a wrong numeric result. The shared API/unit ambiguity remains a handoff finding;
this review does not authorize changing accounting or increasing product defaults.

Register one narrower follow-up before running it: add `--diagnostic-only` to the
same harness, filtering out default cells but changing **no** completion, literal
or engine-equality assertion. Run its 32 cells/64 executions once, with the same
build/time bounds. The no-argument original comparison must retain its failing
assertion. Also replay the unchanged 19-case source-origin-wrapper integration
test (76 executions), which is correctness under diagnostic limits only. This
separates sufficient-budget correctness from the failed budget-equivalence claim;
it does not recover a green 64-cell comparison or qualify LOG defaults.

### Executed evidence and interpretation

[data-budget-results.txt](data-budget-results.txt) retains commands, setup failure,
stopped comparison, negative control, narrower replay and unchanged test replays.
The diagnostic-only run passed all 32 cells (64 engine executions), including
both widths, both buffer sizes and all three invalid-span cases. The unchanged
source-origin-wrapper test passed its 19 cases at two widths/two engines (76
executions); the two indexed-read snapshot/accounting tests also passed. No WSL,
native target, full JSON application, OOM containment or new timing result follows.

Reference counters for both widths have these exact element totals; W32/W64 byte
totals differ because pointer values have different widths:

| Token / span | 32-element input | 65536-element input | Interpretation |
| --- | --- | --- | --- |
| `7` | 247 | 131255 | Delta is twice the buffer-size difference |
| u32 maximum | 1603 | 787651 | Delta is twelve times the buffer-size difference |
| u64 maximum | 2763 | 1443851 | Delta is twenty-two times the buffer-size difference |
| Reversed / empty-end | 68 | 65572 | One buffer-size difference even without reading a token |

All three successful token rows use respectively 203, 1430 and 2430 transitions
at either size. This isolates **logical shape charging**, not an allocation or
speed regression: the physical read-copy improvement remains separately measured.
The 20-digit case exceeds the default million-element reference limit; a smaller
test buffer completes but does not fulfill the accepted line-size contract.
Decision 0031 explicitly excludes incomplete runs from semantic agreement; do
not count the failed default cell as a successful differential test. No evidence
here requires changing the arithmetic, key identity or accepted source semantics.

### Text and numeric contract review

Primary sources accessed 2026-09-29; selected sections, not whole-standard audits:

- [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259), §§4/6–9: JSON permits
  broader number forms than LOG duration tokens; duplicate-name handling differs
  among parsers. Decoded escape equality matters, and unpaired surrogates are an
  interoperability hazard. LOG's duplicate rejection, scalar validity, BOM policy
  and integer-only duration are explicit application restrictions, not generic
  JSON requirements.
- [RFC 3629](https://www.rfc-editor.org/rfc/rfc3629.html), §§3–4/10: valid UTF-8
  excludes overlong encodings and surrogate code points; invalid decoding can
  have security consequences. Byte validity precedes typed use.
- [UAX 15 revision 57, Unicode 17.0](https://www.unicode.org/reports/tr15/tr15-57.html),
  §§1.1–1.4/13: canonical and compatibility equivalence are different; compatibility
  normalization can erase meaningful distinctions. Normalized fragments do not
  necessarily remain normalized when concatenated. The rolling URL served
  revision 58/18.0 during this review; the pinned published revision is the cited
  source. No new Unicode-version conformance claim or normalizer is introduced.
- [Python json 3.14.7 docs](https://docs.python.org/3/library/json.html): token and
  object-pairs hooks expose information needed before coercion/dictionary loss;
  default permissiveness and untrusted-input costs need explicit handling.
  Local `oracle.py` uses separate integer/fraction token classes, duplicate checks,
  Unicode validation and limits. Its inspected implementation is a batch oracle,
  not the ANVL app or a streaming-memory comparison. Python was not rerun here.
- [Python decimal 3.14.7 docs](https://docs.python.org/3/library/decimal.html):
  precision, rounding, signals and traps are context; exact conversion of an
  existing binary float does not recover an intended decimal literal. Fixed-point
  multiplication/division can require explicit rescaling. This supports the
  earlier tie/range counterexamples, not choosing Python as ANVL's numeric runtime.
- [Rust from_utf8](https://doc.rust-lang.org/std/str/fn.from_utf8.html) and
  [Utf8Error](https://doc.rust-lang.org/std/str/struct.Utf8Error.html): a checked
  borrowed UTF-8 view and an incomplete suffix can be represented separately.
  Rolling docs identify 1.98.1; local probes use 1.96.0. The pinned GitHub source
  page failed to load and the raw-source attempt was cancelled after waiting;
  no fresh Rust decoder implementation audit or streaming benchmark is claimed.

Our decision comparison, derived from the frozen LOG contract and those sources:

| Question / same required result | Simplest baseline | Serious alternative | Requirement-derived challenger / disposition |
| --- | --- | --- | --- |
| Whole-line validity, JSON escapes, decoded key equality and exact error precedence | Bounded byte cursor, explicit UTF-8 validation and ANVL JSON decoder | Decode a complete line to scalar text, then ordinary parser/typed decoder | Validate whole line first, retain checked byte spans for unescaped fields and decode escaped keys only when needed. Hypothesis: fewer copies without skipping unknown-field validation. Start explicit decoder; do not select borrowed spans until lifetime and profiling evidence exist. |
| 256-byte decoded service cap, stable ownership through buffer reuse | Copy decoded key into owned bounded storage | Keep whole line alive while keys refer into it | Hybrid temporary views plus owned retained keys. Retaining whole 64 KiB lines for short keys can defeat the memory bound; a view into the next reused buffer is invalid. No public borrow/collection API frozen. |
| Counts, sums and maximum of integer durations | Checked u32 parsing/u64 aggregates | Decimal library with explicitly restricted input/range | Policy-bound adapter preserving raw token class before checked arithmetic. No demonstrated LOG benefit over integers; **no reopen** of LOG numerics. Decimal/bigint stays a later library candidate for an actual fractional or larger-range consumer. |
| Future money/measurement conversion, if requested | Checked scaled integers with fixed scale and explicit rounding | Maintained decimal library with explicit context | Schema/policy-bound generated adapter. Prior positive/negative ties, carry overflow and unchanged destination remain the acceptance witnesses. No current fractional consumer or API; defer selection, not silently coerce floats. |
| Arrays/maps and snapshot alias behavior | Explicit bounded storage/source loops | Owned growable collections / consuming or disjoint operations | Checked reuse behind a stable abstract operation. Grouping experiment distinguishes representation costs; current indexed-read tests preserve the pre-index snapshot. Alias proofs do not authorize reordering checked arithmetic or changing failure order. |
| Work and storage admission | Existing separate engine limits; sufficient-budget correctness | Named per-engine application profiles with measured bounds | Checked access-plan/reuse accounting with an explicit cost contract. Recommend measuring profiles and clarifying units first; do not remove charges or raise defaults merely to pass this test. New cost/authority policy needs its existing approval gate. |

Worked falsifiers for the text alternatives (derivations, not new decoder runs):
`service` and `servic\u0065` are duplicate decoded keys; `é` versus `e` plus
combining acute remain two groups under LOG; 128 copies of `é` occupy 256 UTF-8
bytes, 129 exceed the cap despite only 129 scalars. A chunk ending `F0 9F` is an
incomplete four-byte scalar, not automatically a malformed final stream; EOF there
must reject. `C0 80`, surrogate encoding `ED A0 80` and above-range `F4 90 80 80`
must reject. These enter LOG-003/004's byte-boundary corpus, with all split points,
not a new Unicode or query-language feature. The existing oracle already covers
decoded duplicates, surrogate pairs, unknown-field validation and distinct
normalizations. It does not establish an implemented ANVL decoder.

### B2 review disposition and prioritized development handoff

**B2's finite decision-focused research review is complete; data/libraries and
LOG are not implementation-complete.** The reviewed questions have primary
contract sources, inspected local implementations, alternatives, contrary/worked
cases, executed discriminating grouping/budget evidence and explicit consumers.
The default-budget comparison failed and remains visible. No universal data
representation, decimal/regex primitive or generated adapter is adopted.

| Priority / disposition | Existing owner, prerequisite and latest gate | Acceptance / reopen condition |
| --- | --- | --- |
| 1 — implement profile clarification/measurement next, retain current semantics | LOG-003 with B1/B5/B10; current parser and counter evidence; before claiming default-budget or full-line support | Name cumulative versus live quantities per engine; test just-enough/one-below independently, complete both engines for the frozen app corpus, report physical peak/allocation separately. Compare fixed baseline, bounded read/cursor and approved profile alternative. Approval before a shared semantic budget or changed defaults. Reopen on a workload/profile failure. |
| 2 — library-first UTF-8/JSON/text work | LOG-003; checked byte access, scalar validation and retained-key ownership; before decoder/collection API freeze | TDD against independent literal bytes/errors and existing batch oracle; all split points, overlong/surrogate/truncated forms, escaped duplicates, byte caps and validation-before-filter. LOG-004 adds actual host fragments only after pure behavior; LOG-005 qualifies two hosts, faults and costs. Reopen on unsafe retention or excessive copying. |
| 3 — retain replaceable grouping baseline | B2/B4, LOG-003 then LOG-005; actual ANVL implementation and admitted storage | Reuse three-way study, capacity/overflow/Unicode oracles, first failure and release evidence. Measure actual cardinalities/key lengths/retention; reject regression or unqualified OOM claim. Reopen before public API or changed workload. No adaptive map framework now. |
| 4 — defer extra numeric, regex and array syntax; reuse existing concepts | B2/B7/P07 at a concrete fractional/search/binary consumer, before public API/ABI | Freeze scale/rounding/range/normalization/search complexity and byte compatibility; compare library/scaled/manual/generated options on identical cases. New dependency, semantics or ABI needs approval. Reopen on an unmet real workload, not another language's spelling. |

B3 inherits bounded traversal and retention; B4 owns replaceable abstraction;
B5/B6 own alias, allocation and failure composition; B7 owns host/foreign buffers;
B9 owns versioned text/numeric policies; B10 must keep incomplete evaluations out
of semantic-agreement scores. These are C2 interaction obligations, not claims
that those later reviews are complete. Full campaign C5 reconciliation stays open.

[Documentation validation](data-review-validation.txt) binds current inputs and
checks exact census/interaction/measurement coverage, local references, metadata
and freshness. It does not turn the recorded failed experiment into a pass.
