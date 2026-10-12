# PHP

C1 selected-mechanism screening: 2026-09-29. Selected official manual sections,
not a whole-language, framework, deployment or installed-version assessment.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, useful mechanisms and contrary cases

- [Type declarations](https://www.php.net/manual/en/language.types.declarations.php):
  strict scalar argument behavior is controlled by the calling file. Even in
  strict mode int is accepted for float; internal-function calls have a distinct
  boundary. A callee's declaration alone does not settle every caller's coercion.
- [Exceptions](https://www.php.net/manual/en/language.exceptions.php): finally can
  replace a pending return. If finally throws after a try exception, the later
  exception propagates and the earlier one is retained as previous. This differs
  from Java's resource-suppression rule and the JavaScript IteratorClose witness.
- [Traits](https://www.php.net/manual/en/language.oop5.traits.php): conflicting
  same-name methods require explicit resolution. insteadof selects a provider;
  as adds an alias rather than renaming/removing the original method.

Strength: reusable behavior and typed application APIs can be introduced with
explicit composition controls. Cost: caller configuration, conflict resolution
and failure precedence must be understood together. Coercion may ease integration
but conceal malformed inputs; rejecting all coercions can break otherwise valid
clients. Treat this as a boundary design choice, not a language popularity vote.

## ANVL hypothesis and overlap

F09/F10/F12/F25/F29/F30; B2/B3/B4/B5/B6/B7/B8/B9. Reuse
[application planning](../../experiments/log-cli-001/plan.md) and the
[shared API comparison](../../experiments/process-018/dynamic-api-screening.md).
Trait conflict joins Rust/Eiffel/OCaml abstraction work; strictness joins typed
foreign decoders; cleanup joins the existing Result/primary-secondary comparison.

**Hypothesis:** one explicit, validated boundary contract plus ordinary delegation
can keep request APIs convenient without caller-dependent surprises. Compare
delegation, explicit conflict-resolved composition and generated adapters with
two providers and two caller profiles. Include valid numeric cases, forbidden
coercions, method collisions, aliases and simultaneous body/cleanup failure.
Independent accepted values and event/error traces precede ergonomic measurements.

**Disposition/owner:** B2/B4/B6/B7 at request/decoder and abstraction API review;
B8/B9 handles diagnostics and independently evolved callers. Prerequisites are
equal input/coercion/failure policies, pinned interpreter/configuration and a
bounded real consumer. New traits, coercion or exception policy needs approval.
Reopen on an adapter defect or measured composition/repair burden.

## Limits and next evidence

Manual text was inspected, not user-contributed notes. These are rolling,
multi-version sections; no PHP interpreter ran and no framework throughput or
permission model was assessed. Version evolution and adoption history remain
unresolved beyond explicit source annotations. Select common adapter/conflict
probes in the existing batches; do not manufacture one implementation per language.

## 2026-10-12 check

No corrections. The current release line is PHP 8.5 (released 20 November
2025: pipe operator `|>`, `clone` with property updates, URI extension,
`#[\NoDiscard]`), and PHP 8.6.0 RC3 was available for testing
([release page](https://www.php.net/releases/8.5/en.php)). Enums (singleton
cases; backed enums attach one scalar value), strict-identity `match` with a run-time
`UnhandledMatchError`, property hooks (8.4, incompatible with `readonly`) and
stable in-place sorting (since 8.0) were added as evidence. Generics remain an
external analyzer convention; the [PHP Foundation](https://thephp.foundation/blog/2025/08/05/compile-generics/)
described compile-time generics as experimental with no RFC (August 2025). No execution.
