# Variant payload representation clarification

Status: proposed for owner approval; not authority and not implemented for the
unresolved forms. Decision 0047 remains accepted but incomplete.

## Evidence and gap

Decision 0028 specifies nominal variants by exact definition subject and variant
ordinal. `RuntimeValue::Variant` holds one optional boxed `RuntimeValue`.
Current `RuntimeValue::allocation_result`, reference and SSA allocation paths,
and propagation unwrap single-field payloads directly. Decision 0047 additionally
requires unit, empty tuple and empty record declaration shapes to remain distinct
and all payloads to be checked against the retained catalog.

Neither the inspected runtime model, runtime-value schema, Decision 0028 nor the
accepted Decision 0047 transcript defines how empty/multi-field tuple payloads
and record payloads fit that optional single value. Existing fixtures establish
unit and unary payloads, not a complete packing convention. No external source
can establish an ANVL-specific convention absent from its authority.

The first admission fixture using a source enum declaration was rejected by the
elaborator as `Unsupported("module_shape")`; it is not evidence of a value
validator defect. A corrected fixture materializes the built-in Option catalog
through a supported source record. Its valid values failed admission before the
unit/unary implementation and passed after it. Neither result establishes source
enum elaboration support.

## Recommended in-memory contract

Keep the outer exact enum definition and variant ordinal mandatory. Interpret
the payload solely using that variant's checked declaration:

| Checked variant shape | Runtime payload |
| --- | --- |
| Unit | `None` |
| Tuple with one field | `Some(field_value)` (existing convention) |
| Tuple with zero or multiple fields | `Some(RuntimeValue::Tuple(values))`, exact arity/order |
| Record, including empty or single-field | `Some(RuntimeValue::Tuple(values))`, exact declaration field order |

The outer variant identity and checked shape disambiguate tuple and record
payloads; field names and payload kinds remain part of the complete declaration
identity. A record payload does not invent a second nominal record definition.
Unit remains distinguishable from empty tuple/record by absent versus present
payload; empty tuple versus empty record is distinguished by the exact variant
ordinal and its shape-complete enum declaration. This establishes admissibility
of explicitly supplied untyped data, not the data's historical origin.

Admission charges the enclosing value, any tuple container and each child in
declaration order, with one shared caller budget and actual traversal depth.
It must not clone/substitute a whole payload list before checking fuel. Wrong
kind, identity, ordinal, arity and child type fail before execution.

## Alternatives and tradeoffs

- Always tuple-wrap every non-unit payload: simpler uniform representation, but
  changes existing Option/Result allocation and propagation representations and
  their historical observations. Not recommended for this clarification.
- Add a tagged variant-payload enum to RuntimeValue: more locally explicit, but
  changes every value visitor, codec, observation and fixture. The checked outer
  declaration already supplies that information. Defer to a separately versioned
  representation change if a demonstrated consumer requires it.
- Use RuntimeValue::Record for record payloads: would require specifying a new
  payload record identity or reusing an enum identity as a record identity. Avoid
  introducing either extra nominal entity or kind ambiguity.

The recommended convention is less uniform because it preserves unary unwrapping.
It reuses existing tuple storage without new tags or digest domains. It does not
authorize a public nominal wire API, source syntax changes, arbitrary numeric
limits, source enum elaboration, ABI/layout changes or release claims.

## Acceptance evidence required after approval

Positive and negative checked-catalog tests for every row, including empty and
single-field record payloads, nested generics, wrong ordinals/subjects, mismatched
container/field counts, exact/insufficient fuel and depth, and both target widths.
Preserve the existing Option/Result/AllocError behavior. Then integrate the same
convention into nominal SSA operation and runtime boundary checks, with the full
Decision 0047 consumer and performance qualification still mandatory.

Owner action requested: approve the recommended in-memory convention, or choose
a representation change before the remaining forms are implemented.
