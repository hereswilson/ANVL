# Decision 0022: bounded typed pattern usefulness

- Status: accepted
- Date: 2026-08-15
- Scope: M1B-005 typed patterns, constructor identity, usefulness,
  exhaustiveness, diagnostics, and deterministic limits
- Core source semantics changed: yes; every match is total and record patterns
  gain explicit final `..`
- Experiment: `pattern-usefulness-001`
- Owner authorization: repository owner `hereswilson` approved the revised six
  decisions on 2026-08-15

## Outcome

Type-check every Core-0 pattern against the exact canonical scrutinee or
payload type, then use one crate-private bounded Maranget-style usefulness
relation for both unreachable-arm detection and final exhaustiveness. The
matrix and its constructors are replaceable compiler state, not stable TSG,
interface, cache, ABI, transaction, protocol, or runtime formats.

Bare identifier patterns always bind. Enum constructors are syntactically
qualified and have the private identity `(parent stable nominal symbol,
normalized variant name)`. User and generated prelude variants provide their
declared order, shape, and generic field templates once at the resolver/type
boundary. Pattern checking substitutes the exact nominal arguments before
usefulness analysis.

## Totality, guards, and records

Every match expression is exhaustive because Core-0 defines no fall-through
value or `MatchError`. Closed enums, `bool`, unit, tuples, structs, and nested
products expose finite constructors. Integers, floats, characters, text,
arrays, functions, `Box`, and other open or opaque domains retain an
unmentioned remainder that only `_` or a bare binding can cover.

Arms are tested in source order. A guarded arm is checked for reachability and
its guard is checked as `bool`, but it never contributes coverage. M1B-005 does
not evaluate, constant-fold, or effect-analyze guards.

A record pattern without `..` names every declared field exactly once. A
single `..` may appear only after all named fields and explicitly ignores every
unlisted field. Omission without `..`, unknown fields, duplicate fields, and
duplicate bindings are errors before usefulness. Field source order is
irrelevant; checking and reconstruction use declaration order. This syntax is
record-only and does not add ranges, slices, array rest, spread, or record
update.

`never` and zero-variant enums are uninhabited under Core-0's no-unsafe value
model. An empty match over either is exhaustive, every supplied arm is
unreachable, and an empty match synthesizes `never` when no result type is
expected.

## Diagnostics and limits

T3020 reports exactly one deterministic smallest source-shaped missing witness
per non-exhaustive match. Constructor and field choice follows declaration
order; payloads remain `_` until more detail is needed to demonstrate the
missing space. T3021 points to the later arm made wholly unreachable by earlier
valid unguarded rows. Primary name, pattern-type, poison, or pattern-limit
failure suppresses dependent T3020/T3021 diagnostics.

The generated Core-0 defaults are:

| Resource | Limit |
| --- | ---: |
| Pattern depth | 256 |
| Specialization steps | 1,000,000 |
| Simultaneously live matrix cells | 262,144 |
| Witness nodes | 4,096 |
| Witnesses per match | 1 |

Counters use checked arithmetic and charge before consumption. Exhaustion emits
T3007 with stable in-memory resource, limit, and attempted facts, clears
partially accepted type state, and cannot publish a build-accepted graph.
Elapsed time and cancellation may abort an invocation but never select a source
semantic result. Increases are compatible; decreases require authority review.

## Alternatives and evidence

The pre-registered experiment compared a Maranget usefulness matrix, recursive
constructor-space subtraction, and analysis after runtime lowering across 38
frozen adversarial scenarios and 16 primary, first-party, or repository
sources. Both exact source-level candidates passed all scenarios; the matrix
had less private state and modeled work. Post-lowering analysis failed nine
scenarios and the M1B/M1D boundary. The owner-approved post-freeze amendment
adds seven explicit record-rest holdouts without rewriting the frozen inputs.

Start with direct specialization and stable declaration indexes only. Add
constructor grouping, relevancy pruning, memoization, or a different
representation only when representative measurements demonstrate pressure and
the frozen, amended, independent, mutation, and metamorphic corpora remain
equivalent.

## Migration and revisit triggers

M1D may lower accepted typed patterns independently. Rollback removes the
private typed-pattern and matrix implementation while retaining constructor
authority, source grammar, diagnostics, limits, and corpora for a replacement.

Reopen this decision when ranges, slices, array rest, or-patterns, aliases with
subpatterns, open variants, GADTs, refinements, view/active patterns, pattern
synonyms, unsafe invalid values, or measured limit pressure enter scope; when a
later guard representation can improve precision without changing source
meaning; or when independent implementation, fuzzing, security review, or user
evaluation finds a semantic, diagnostic, resource, or usability failure.
