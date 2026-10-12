# Gleam

Catalogued and sources consulted: 2026-09-29. **Targeted official-documentation
review, not an implementation audit or completed comparative evaluation.**
Rolling tour pages and library references are not frozen experiment pins.
No Gleam compiler, benchmark or candidate experiment was run.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Recorded knowledge and candidate integrations

The source facts below are documented mechanisms; ANVL applications and trials
are our hypotheses. **All new trials in this table remain unrun candidates.**

| Mechanism and primary source | ANVL route and existing baseline | Tradeoff and discriminating comparison |
| --- | --- | --- |
| [Checked dynamic decoders](https://hexdocs.pm/gleam_stdlib/gleam/dynamic/decode.html), including an editor action that generates editable decoder source | F05/F16/F28/F30/F32/F34, B2/B7/B8; explicit validation and handwritten adapters | Compare handwritten, generated and schema-driven decoders on the same log records. Independent valid/wrong-type/missing/nested/oversized inputs must agree; measure error paths, allocation, tokens and repair effort. Unknown external data stays confined until validated, not an unchecked dynamic escape. |
| [Use](https://tour.gleam.run/advanced-features/use/) turns the following code into a callback; [pipelines](https://tour.gleam.run/functions/pipelines/) pass results into subsequent calls | F07/F08/F23, B3/B6, P09; ordinary calls, explicit callbacks and current propagation | Compare a fallible resource/transform flow for nesting and total task cost. Test callback invocation count, capture/lifetime, cleanup and effect order; no invisible authority. Gleam itself warns that overusing use can reduce clarity. Neither form is in the current ANVL grammar. |
| [Labelled arguments](https://tour.gleam.run/functions/labelled-arguments/), with separate public labels and internal names; no argument-dictionary runtime work | F09, B3, P09; positional calls and explicit options records | Compare same-typed multi-argument APIs; seed swapped arguments and renamed labels. Measure repair/readability versus extra tokens. Freeze expression-evaluation order independently of label reordering. F09 has no complete ANVL convenience implementation. |
| [Bit arrays](https://tour.gleam.run/data-types/bit-arrays/) express segment sizes, signedness and endianness | F05/F22, B2/B7; byte-library parser versus dedicated pattern syntax | Use independent binary fixtures, truncation, impossible lengths and endian/signedness faults. Measure bounds/overflow checks, allocations and speed. The tour documents limited JavaScript support; do not generalize one backend result. ANVL tracks binary packing, not equivalent source syntax. |
| [Typed actors](https://hexdocs.pm/gleam_otp/gleam/otp/actor.html) and [restart strategies](https://hexdocs.pm/gleam_otp/gleam/otp/static_supervisor.html) | F25/F26/F27, B5; sequential control, structured tasks and bounded owned messages | Reuse the concurrency workload: full queues, failed owner, duplicate acknowledgements, restart storms and cancellation-after-acceptance. Measure history correctness, recovery bounds and retention. OTP is BEAM infrastructure, not a guarantee supplied by syntax or the JS target. Typed messages do not prove liveness. |
| [TypeScript declarations](https://gleam.run/documentation/gleam-toml-reference/#javascript.typescript_declarations) for JavaScript output and [explicit externals](https://gleam.run/documentation/externals/) | F22/F30/F33, B7/B9; existing component/host adapter and handwritten bindings | Compare a generated consumer wrapper with the same handwritten contract; inject wrong foreign results, absent target implementations and schema drift. Measure cold integration effort and boundary overhead. External annotations are trusted, not proof of foreign code; no new ANVL JS backend is selected. |
| [Opaque types and smart constructors](https://tour.gleam.run/advanced-features/opaque-types/) | F10/F18/F24, B4; ANVL visibility/records/contracts | Compare a validated identifier API and attempt construction/pattern matching outside its boundary. This tests ergonomics and invariant protection; related ANVL foundations already exist, so do not count it as a wholly missing concept. |

## 2026-09-29 callable/abstraction screening follow-through

Rechecked the tour's use, labelled-argument and opaque-type pages for the
[CLU/OCaml/Rust comparison](../../experiments/process-018/callable-screening.md).
The inspected use expansion places subsequent code in the last callback argument;
it is not a guarantee of callback invocation, early return or resource cleanup.
The tour's own overuse warning is contrary evidence to a universal readability
claim. The labelled page supports compile-time parameter association, but this
pass did not establish effectful argument evaluation order across both backends.
That remains unknown, not permission to infer it from source appearance.

Overlap: use/pipelines are callback/call conveniences; they are not a separate
effect handler or ownership model. Opaque constructors overlap with existing ANVL
private-representation foundations and the CLU/OCaml abstraction goal. Do not make
three implementation tasks for the same invariant boundary.

Hypothesis: an optional compact view could reduce nesting while retaining visible
invocation/escape/effect facts. Ordinary calls and explicit state are controls.
Falsify with a zero-call branch, repeated callback, effectful reordered arguments,
or a user who predicts the wrong cleanup behavior. The shared dossier defines
oracles, costs and stops; its Rust witnesses test underlying distinctions, **not
Gleam's compiler or ANVL sugar**. An AI-generated compact view remains unproven and
must preserve source round-trip/authority constraints under P09.

**Disposition: reuse the abstraction goal; defer syntax until B3/B6/P09 testing.**
PROCESS-018 owns screening, B3 owns callable/call-resolution freeze, B6 owns
failure/cleanup and B8 owns any claimed human/agent advantage. Freeze compiler,
target and evaluation-order rules before a Gleam comparison; approved ANVL
callable/capture support is a prerequisite for integration. Reopen on a real API
port or a reproducible equal-contract benefit. New syntax retains owner approval.
Other candidate rows above remain their own scoped obligations, not completed
decoding, OTP, binary-format or foreign-interface studies.

## Existing evidence, disposition and activation

[Decision 0016](../../spec/decisions/0016-layered-module-package-frontier.md)
already studied Gleam's modules/imports and package boundaries. That does not
establish the additional features above. The [inventory](../language-feature-inventory-2026.md)
and [grammar](../../spec/grammar/core0.ebnf) govern the ANVL comparison's current scope.

The [batch audit](../feature-design-evidence-audit-2026.md#shared-comparison-batches-routing-labels-not-new-tasks)
owns activation: B2 at data-library review, B3 before callable/call-resolution
freeze, B4 before abstraction commitments, B5 before concurrency/recovery
guarantees, B6 before failure/effect changes, B7 before host/ABI commitments,
B8 before generation/productivity claims, B9 before package/migration commitments.
Its existing owner runs each comparison; PROCESS-018 maintains this record.
The [LOG plan](../../experiments/log-cli-001/plan.md) keeps scheduling authority.

Suggested first investigation: decoders on the log workload and API ergonomics
once the callable/record prerequisites support an equal comparison. Binary syntax
and supervised actors stay with their existing consumer gates. This is a research
priority suggestion, not a change to the current implementation order or approval.

## Remaining evidence

2026-09-29 B3 follow-through: the [shared review](../../experiments/process-018/callable-screening.md#b3-research-synthesis-and-review-disposition--2026-09-29)
rechecks the official use-expansion guide, including its clarity caution, and
compares ordinary loop, pull and synchronous push in a bounded Rust host probe.
This is not Gleam execution or an ANVL use-syntax benefit result. Inspectable
expansion stays a B3/B8/P09 candidate after callable semantics and equal-task
repair/cost evidence; ordinary calls/options records remain the source baseline.

Implementation/version pins, detailed failure reports and contrary designs,
cross-target behavior, formal/effect interactions, frozen measurements and
independent user outcomes remain open. The developer-experience hypothesis is a
small consistent core with useful libraries/tooling, not importing all of Gleam's
restrictions. We have not measured ANVL improvements or reviewed the entire compiler.

Next active proposal follows the [evidence workflow](README.md#evidence-and-disposition).
Record sources, competing designs and stop criteria before testing. Changing
syntax, runtime behavior or dependencies still requires the existing approval gates.

## 2026-10-12 check

Current compiler: Gleam v1.19.0 ([release post, 2026-10-05](https://gleam.run/news/gleam-doesnt-compile-to-erlang-source-anymore/)).
Its BEAM backend now emits Erlang abstract forms instead of Erlang source; the
post describes no syntax or semantic change. gleam_stdlib is 1.0.5. The
`hexdocs.pm/gleam_stdlib/...` links above now redirect to
`gleam-stdlib.hexdocs.pm`, so they still resolve.

No corrections to the statements above. The [FAQ](https://gleam.run/frequently-asked-questions/)
still lists exceptions, mutation, type classes/traits, optional arguments and
linear/affine types as not planned. The language tour still warns against
overusing `use`. New matrix detail: `==` is structural for every type and the
two operands must have the same type. Ordering is never implicit: `<` works only
on Int, `<.` only on Float, and sorting takes an explicit `fn(a, a) -> Order`.
The recursion page (loop absence) and the gleam_otp actor page could not be
refetched today because of rate limits. Their earlier wording is kept.
