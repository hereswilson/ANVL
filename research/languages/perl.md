# Perl

C1 selected-mechanism screening: 2026-09-29. Selected official context and binary
packing references deepen the inherited text-processing summary.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and findings

- [perldata](https://perldoc.perl.org/perldata): scalar and list context can change
  the operation performed. A scalar filehandle read obtains one line while list
  context reads the remaining lines. Context therefore affects consumption and
  retention, not merely result presentation.
- [perlpacktut](https://perldoc.perl.org/perlpacktut): templates compactly describe
  binary/text fields, but a greedy A* field can consume data intended for a later
  field. Length-bound templates and explicit byte order address different
  concerns; native layout/representation is not a portable wire contract.

Strength: compact text/binary operations and reusable conventions for practical
data work. Contrary boundary: callers can alter hidden work and a short template
can obscure field boundaries. Explicit length/stream/endian APIs are longer but
make consumption inspectable. Round-trip alone can preserve the same wrong
interpretation on both sides; use independent bytes and truncation fixtures.

## ANVL hypothesis and overlap

F05/F09/F30; B2/B3/B7/B10. Reuse the
[log workload](../../experiments/log-cli-001/plan.md) and
[shared API comparison](../../experiments/process-018/dynamic-api-screening.md).
Gleam supplies binary/decoder overlap; C/Fortran/COBOL supply representation and
layout; Python/JavaScript supply streaming. These routes need one common corpus,
not distinct parser features for each language.

**Hypothesis:** typed library combinators with explicit input-consumption and
length/byte-order contracts can match useful packing density while improving
error locality and bounded-memory behavior. Compare ordinary parsing, a schema
library and dedicated notation on one fixed record layout and streaming log.
Use literal expected bytes, truncated/oversized lengths, a greedy-field control,
Unicode byte-versus-character lengths and a request for only the first record.
Reject different accepted bytes or unexpected consumption before measuring peak
retention, allocations, throughput and total repair cost.

**Disposition/owner:** library-first comparison, B2/B3/B7 at text/binary API review
before qualifying the consumer; B10 checks optimization equivalence. Prerequisites:
versioned byte profile, independent oracle, pinned interpreter/options for Perl
replay and identical resource bounds. New syntax/layout semantics need approval.
Reopen for an actual parser bottleneck, portability defect or diagnosis burden.

## Historical and evidence limits

Rolling manuals include old examples; their dates do not qualify modern targets.
The packing tutorial's broad short-input wording is not a frozen error contract:
field-specific missing/truncated behavior needs the exact pack/unpack reference
and a pinned replay before selecting it as an oracle. No Perl program executed;
no new class-system or unsafe-pointer capability is inferred. Adoption causes
remain unknown. B2's current host/ANVL comparison need not wait for a foreign
installation to test representation/consumption tradeoffs.

## 2026-10-12 check

No corrections to the claims above. Version status: perldoc marks
**5.44.0** (released 15 July 2026) as the latest release. According to
[perlexperiment](https://perldoc.perl.org/perlexperiment):
- `class` syntax, `any`/`all` and named signature parameters (new in 5.44) are
  still experimental.
- try/catch has been accepted since 5.40 when no `finally` block is used.
- Signatures have been stable since 5.36.

Added sort (stable mergesort since 5.8.0), List::Util search/dedup and exception
evidence. No execution.
